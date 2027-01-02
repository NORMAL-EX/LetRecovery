#!/usr/bin/env python3
# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
"""把 announcements/ 里的 Markdown 公告合成客户端读取的 index.json。

用法（在仓库根目录）：
    python tools/announcements/build.py --check                 只检查，不写文件
    python tools/announcements/build.py --output index.json     检查并生成

写法见 announcements/README.md，接口格式见 docs/ANNOUNCEMENTS.md。只用标准库。
检查规则与客户端 desktop/src/core/announcements.rs 保持一致，写错的公告在发布前就会报出来。
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
from pathlib import Path

SCHEMA_VERSION = 1
MAX_ANNOUNCEMENTS = 50
MAX_RESPONSE_BYTES = 512 * 1024
MAX_ID_LENGTH = 80
MAX_TITLE_CHARS = 80
MAX_BODY_CHARS = 20_000
KINDS = ("tip", "popup")
LEVELS = ("info", "success", "warning", "critical")
LANGUAGES = ("zh-CN", "zh-TW", "en-US", "ja-JP", "ko-KR", "fr-FR", "de-DE")
BEIJING = dt.timezone(dt.timedelta(hours=8))
FIELDS = {
    "kind", "level", "title", "start", "end", "link", "link_text",
    "languages", "min_version", "max_version", "form", "public",
}
# 正文里的脚本（docs/LETSCRIPT.md）：语言的版本，和从哪个版本的软件开始支持。更早的版本会把脚本当成代码显示出来，
# 所以带脚本的公告自动只给这个版本以后的看
SCRIPT_VERSION = 1
SCRIPT_SINCE = "1.0.0.1"
MAX_FORM_FIELDS = 20
TRANSLATION_FIELDS = {"title", "link_text"}


class AnnouncementError(Exception):
    """公告写错了；消息直接显示给写公告的人。"""


def split_front_matter(text: str, name: str) -> tuple[dict[str, str], str]:
    lines = text.lstrip("\ufeff").replace("\r\n", "\n").split("\n")
    if not lines or lines[0].strip() != "---":
        raise AnnouncementError(f"{name}: 第一行必须是 ---")
    try:
        end = next(i for i, line in enumerate(lines[1:], 1) if line.strip() == "---")
    except StopIteration:
        raise AnnouncementError(f"{name}: 开头的设置没有用 --- 结束") from None
    fields: dict[str, str] = {}
    for number, line in enumerate(lines[1:end], 2):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        key, colon, value = line.partition(":")
        key, value = key.strip(), value.strip()
        if not colon:
            raise AnnouncementError(f"{name} 第 {number} 行: 应写成“名称: 内容”")
        if key in fields:
            raise AnnouncementError(f"{name} 第 {number} 行: {key} 写了两次")
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        fields[key] = value
    return fields, "\n".join(lines[end + 1:]).strip()


def parse_time(value: str, name: str, field: str, *, end: bool) -> int:
    """北京时间；只写日期时，start 从当天 0 点开始，end 到当天结束。"""
    for pattern in ("%Y-%m-%d %H:%M", "%Y-%m-%d"):
        try:
            moment = dt.datetime.strptime(value, pattern).replace(tzinfo=BEIJING)
        except ValueError:
            continue
        if end and pattern == "%Y-%m-%d":
            moment += dt.timedelta(days=1)
        return int(moment.timestamp())
    raise AnnouncementError(f"{name}: {field} 应写成 2026-12-25 或 2026-12-25 18:00")


def check_text(title: str, body: str, name: str) -> None:
    if not title.strip():
        raise AnnouncementError(f"{name}: 缺少 title")
    if len(title) > MAX_TITLE_CHARS:
        raise AnnouncementError(f"{name}: title 最多 {MAX_TITLE_CHARS} 字")
    if len(body) > MAX_BODY_CHARS:
        raise AnnouncementError(f"{name}: 正文最多 {MAX_BODY_CHARS} 字")


def check_fields(fields: dict[str, str], known: set[str], name: str) -> None:
    unknown = sorted(set(fields) - known)
    if unknown:
        raise AnnouncementError(f"{name}: 不认识的设置 {', '.join(unknown)}")


def has_script(body: str) -> bool:
    """正文里有没有 ```letscript 代码块。写在别的代码块里的不算。"""
    fence = ""
    for line in body.split("\n"):
        match = re.match(r"\s*(`{3,})\s*([^`]*)$", line)
        if not match:
            continue
        ticks, info = match.group(1), match.group(2).strip().lower()
        if fence:
            if not info and len(ticks) >= len(fence):
                fence = ""
        elif info == "letscript":
            return True
        else:
            fence = ticks
    return False


def parse_form(value: str, name: str) -> dict[str, dict]:
    """收哪些内容，如 `rating 1-5; liked 甲|乙|丙; text 500`。

    服务器只收这里写了的：数字要在范围内，选项要是列出来的，文字不能超过这么多字。
    """
    fields: dict[str, dict] = {}
    for part in value.split(";"):
        key, _, rule = part.strip().partition(" ")
        rule = rule.strip()
        if not key and not rule:
            continue
        if not re.fullmatch(r"[a-z][a-z0-9_]{0,31}", key):
            raise AnnouncementError(f"{name}: form 里的名称 {key!r} 只能用小写字母、数字和下划线")
        if key in fields:
            raise AnnouncementError(f"{name}: form 里 {key} 写了两次")
        if match := re.fullmatch(r"(-?\d+)-(\d+)", rule):
            low, high = int(match[1]), int(match[2])
            if not low < high <= 1_000_000:
                raise AnnouncementError(f"{name}: form 里 {key} 的范围不对")
            fields[key] = {"type": "number", "min": low, "max": high}
        elif "|" in rule:
            options = [option.strip() for option in rule.split("|")]
            if len(options) > 50 or len(set(options)) != len(options) or not all(options):
                raise AnnouncementError(f"{name}: form 里 {key} 的选项有空的、重复的，或者超过 50 个")
            if any(len(option) > 60 for option in options):
                raise AnnouncementError(f"{name}: form 里 {key} 的选项太长，最多 60 字")
            fields[key] = {"type": "choice", "options": options}
        elif rule.isdigit() and 1 <= int(rule) <= 2000:
            fields[key] = {"type": "text", "max": int(rule)}
        else:
            raise AnnouncementError(
                f"{name}: form 里 {key} 后面要写 1-5（数字范围）、甲|乙（选项）或 500（最多多少字）"
            )
    if not fields or len(fields) > MAX_FORM_FIELDS:
        raise AnnouncementError(f"{name}: form 要有 1 到 {MAX_FORM_FIELDS} 项")
    return fields


def script_settings(fields: dict[str, str], body: str, kind: str, name: str) -> dict:
    """带脚本的公告多出来的几项。"""
    if not has_script(body):
        for key in ("form", "public"):
            if fields.get(key):
                raise AnnouncementError(f"{name}: 写了 {key}，但正文里没有 letscript 脚本")
        return {}
    if kind != "popup":
        raise AnnouncementError(f"{name}: 只有弹窗（popup）能写脚本")
    settings: dict = {"script": SCRIPT_VERSION}
    if fields.get("form"):
        form = parse_form(fields["form"], name)
        public = [key.strip() for key in fields.get("public", "").split(",") if key.strip()]
        for key in public:
            if key not in form:
                raise AnnouncementError(f"{name}: public 里的 {key} 不在 form 里")
            if form[key]["type"] == "text":
                raise AnnouncementError(f"{name}: {key} 是用户写的文字，不能公布")
        settings["form"] = {"fields": form, "public": public}
    elif fields.get("public"):
        raise AnnouncementError(f"{name}: 写了 public，但没有 form")
    elif re.search(r"\b(submit|send)\s*\(", body):
        raise AnnouncementError(f"{name}: 脚本里要提交内容，开头要用 form 写明收哪些")
    return settings


def version_key(text: str) -> tuple[int, ...]:
    return tuple(int(part) for part in text.lstrip("v").split("."))


def read_entry(path: Path, announcement_id: str) -> dict:
    fields, body = split_front_matter(path.read_text(encoding="utf-8"), path.name)
    check_fields(fields, FIELDS, path.name)
    kind = fields.get("kind", "")
    if kind not in KINDS:
        raise AnnouncementError(f"{path.name}: kind 应是 tip（提示条）或 popup（弹窗）")
    level = fields.get("level", "info")
    if level not in LEVELS:
        raise AnnouncementError(f"{path.name}: level 应是 {' / '.join(LEVELS)}")
    title = fields.get("title", "")
    check_text(title, body, path.name)
    if kind == "popup" and not body:
        raise AnnouncementError(f"{path.name}: 弹窗公告要有正文")
    entry: dict = {"id": announcement_id, "kind": kind, "level": level, "title": title, "body": body}
    link = fields.get("link", "")
    if link:
        if not re.fullmatch(r"https?://\S+", link):
            raise AnnouncementError(f"{path.name}: link 应是 https:// 开头的网址")
        entry["link"] = {"text": fields.get("link_text") or "查看详情", "url": link}
    elif fields.get("link_text"):
        raise AnnouncementError(f"{path.name}: 写了 link_text，但没有 link")
    if fields.get("start"):
        entry["starts_at"] = parse_time(fields["start"], path.name, "start", end=False)
    if fields.get("end"):
        entry["ends_at"] = parse_time(fields["end"], path.name, "end", end=True)
    if entry.get("starts_at", 0) >= entry.get("ends_at", float("inf")):
        raise AnnouncementError(f"{path.name}: end 早于 start")
    languages = [code.strip() for code in fields.get("languages", "").split(",") if code.strip()]
    for code in languages:
        if code not in LANGUAGES:
            raise AnnouncementError(f"{path.name}: 不支持的语言 {code}")
    if languages:
        entry["languages"] = languages
    for key in ("min_version", "max_version"):
        if fields.get(key):
            if not re.fullmatch(r"v?\d+(\.\d+)*", fields[key]):
                raise AnnouncementError(f"{path.name}: {key} 应写成 1.0.0.1 这样的版本号")
            entry[key] = fields[key]
    settings = script_settings(fields, body, kind, path.name)
    if settings:
        entry.update(settings)
        if version_key(entry.get("min_version", "0")) < version_key(SCRIPT_SINCE):
            entry["min_version"] = SCRIPT_SINCE
    return entry


def build(source: Path, now: int) -> tuple[dict, list[str]]:
    """返回 (index.json 的内容, 因为过期而没有写入的公告)。"""
    entries: dict[str, dict] = {}
    translations: list[tuple[str, str, Path]] = []
    for path in sorted(source.glob("*.md")):
        # README 与下划线开头的文件（写到一半的、示例）不发布
        if path.name.startswith("_") or path.name.lower() == "readme.md":
            continue
        stem = path.name[: -len(".md")]
        base, dot, code = stem.rpartition(".")
        if dot and code in LANGUAGES:
            translations.append((base, code, path))
            continue
        if not re.fullmatch(r"[A-Za-z0-9._-]+", stem) or len(stem) > MAX_ID_LENGTH:
            raise AnnouncementError(
                f"{path.name}: 文件名就是公告的标识，只能用字母、数字和 . _ -，最长 {MAX_ID_LENGTH} 个字符"
            )
        entries[stem] = read_entry(path, stem)
    for base, code, path in translations:
        if base not in entries:
            raise AnnouncementError(f"{path.name}: 找不到对应的 {base}.md")
        fields, body = split_front_matter(path.read_text(encoding="utf-8"), path.name)
        check_fields(fields, TRANSLATION_FIELDS, path.name)
        check_text(fields.get("title", ""), body, path.name)
        if has_script(body) and "script" not in entries[base]:
            raise AnnouncementError(f"{path.name}: 译文里有脚本，但原文没有")
        translation = {"title": fields["title"], "body": body}
        if fields.get("link_text"):
            translation["link_text"] = fields["link_text"]
        entries[base].setdefault("translations", {})[code] = translation
    # 新的排在前面（文件名以日期开头）
    ordered = [entries[key] for key in sorted(entries, reverse=True)]
    expired = [entry["id"] for entry in ordered if entry.get("ends_at", now + 1) <= now]
    active = [entry for entry in ordered if entry["id"] not in expired]
    if len(active) > MAX_ANNOUNCEMENTS:
        raise AnnouncementError(f"同时有效的公告最多 {MAX_ANNOUNCEMENTS} 条，现在有 {len(active)} 条")
    return {"schema_version": SCHEMA_VERSION, "announcements": active}, expired


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    parser = argparse.ArgumentParser(description="合成 LetRecovery 公告")
    parser.add_argument("--source", type=Path, default=root / "announcements")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true", help="只检查")
    group.add_argument("--output", type=Path, help="生成的 JSON 文件")
    arguments = parser.parse_args()
    now = int(dt.datetime.now(dt.timezone.utc).timestamp())
    try:
        feed, expired = build(arguments.source, now)
        text = json.dumps(feed, ensure_ascii=False, indent=2) + "\n"
        if len(text.encode("utf-8")) > MAX_RESPONSE_BYTES:
            raise AnnouncementError(f"公告总大小超过 {MAX_RESPONSE_BYTES // 1024} KB")
    except AnnouncementError as error:
        print(f"错误：{error}", file=sys.stderr)
        return 1
    for announcement_id in expired:
        print(f"已过期，不再发布：{announcement_id}")
    for entry in feed["announcements"]:
        print(f"{entry['kind']:5} {entry['level']:8} {entry['id']}  {entry['title']}")
    print(f"共 {len(feed['announcements'])} 条")
    if arguments.output:
        arguments.output.parent.mkdir(parents=True, exist_ok=True)
        arguments.output.write_text(text, encoding="utf-8", newline="\n")
        print(f"已写入 {arguments.output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
