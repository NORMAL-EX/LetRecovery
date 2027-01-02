# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
"""生成随包的图标矢量（FluentRS 的 gen/icons_ext.rs）。

Windows 11 自带 Segoe Fluent Icons，直接用系统字体；Windows 7 / 8.1 / 10 和 PE 没有，用这里生成的矢量。
图形取自 LRICONS：文件名就是码位，同一个码位的图形和系统字体对应，各个系统上看起来一样。

    python next-ui/tools/gen_icons.py <LRICONS 文件夹>

用到哪些码位由脚本自己找：界面库和软件源码里写的 '\\u{E711}'。新用了图标以后重新运行一次就行，
忘了运行时测试 `every_icon_also_works_without_the_system_icon_font` 会报出来。
"""
import csv
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
LIB = ROOT / "third_party/FluentRS/crates/fluent/src"
OUT = LIB / "gen/icons_ext.rs"
SOURCES = [LIB, ROOT / "next-ui/src", ROOT / "desktop/src", ROOT / "pe/src", ROOT / "setup/src"]
# 字体的设计单位：一个字框是 2048 × 2048
EM = 2048
TOKEN = re.compile(r"([MLHVQZ])([^MLHVQZ]*)")
ARGS = {"M": 2, "L": 2, "H": 1, "V": 1, "Q": 4, "Z": 0}


def wanted():
    """源码里写着的码位。SymbolIcon 的枚举值换成它实际取用的字形"""
    table = (LIB / "gen/icons.rs").read_text(encoding="utf-8")
    symbols = {int(a, 16): int(b, 16) for a, b in re.findall(r"\(0x([0-9A-F]{4}), 0x([0-9A-F]{4})\)", table)}
    found = set()
    for folder in SOURCES:
        for file in folder.rglob("*.rs"):
            # tokens.rs 里有控件模板用的字形（文本框的清除按钮、信息栏的图标），其余生成的文件是动画和图标自己
            if file.parent.name == "gen" and file.name != "tokens.rs":
                continue
            for code in re.findall(r"\\u\{([0-9a-fA-F]{4})\}", file.read_text(encoding="utf-8")):
                code = int(code, 16)
                if 0xE000 <= code < 0xF900:
                    found.add(symbols.get(code, code))
    return sorted(found)


def figures(d, dy):
    """SVG 路径 → [(起点, 线段)]，竖直移动 dy。线段只有直线（2 个数）和三次贝塞尔（6 个数）"""
    figs, pos = [], (0.0, 0.0)
    for command, raw in TOKEN.findall(d):
        values = [float(v) for v in raw.replace(",", " ").split()]
        if command == "Z":
            continue
        for i in range(0, len(values), ARGS[command]):
            v = values[i : i + ARGS[command]]
            if command == "M" and i == 0:
                pos = (v[0], v[1] + dy)
                figs.append((pos, []))
                continue
            if command == "H":
                end = (v[0], pos[1])
            elif command == "V":
                end = (pos[0], v[0] + dy)
            else:
                end = (v[-2], v[-1] + dy)
            if command == "Q":
                # 二次贝塞尔换成等价的三次
                q = (v[0], v[1] + dy)
                c1 = [a + (b - a) * 2 / 3 for a, b in zip(pos, q)]
                c2 = [a + (b - a) * 2 / 3 for a, b in zip(end, q)]
                figs[-1][1].append((*c1, *c2, *end))
            else:
                figs[-1][1].append(end)
            pos = end
    return figs


def number(v):
    return f"{round(v, 1) + 0.0:.1f}"


def main():
    folder = pathlib.Path(sys.argv[1])
    with open(folder / "glyphs.csv", encoding="utf-8-sig") as f:
        boxes = {row["file"]: row for row in csv.DictReader(f)}
    codes = wanted()
    missing = [f"U+{code:04X}" for code in codes if f"{code:04X}.svg" not in boxes]
    if missing:
        sys.exit(f"LRICONS 里没有：{missing}")
    lines = [
        "// 自动生成（next-ui/tools/gen_icons.py）—— 请勿手改。LetRecovery 补丁 0009。",
        "// 来源：LRICONS，包内许可写明 No Copyright - Free to Use。按码位从小到大排，`icons::find` 靠它二分查找。",
        "#![allow(clippy::all)]",
        "use super::icons::{Icon, IconPath};",
        "use crate::lottie::{Fig, Seg};",
        "pub static ICONS: &[Icon] = &[",
    ]
    for code in codes:
        name = f"{code:04X}.svg"
        text, box = (folder / name).read_text(encoding="utf-8"), boxes[name]
        left = float(re.search(r'viewBox="([-\d.]+) ', text).group(1))
        # 文件里的画布按图形裁过、四周留了一点空。还原到整个字框里的位置，大小和系统字体才一样
        margin = float(box["bbox_xmin"]) - left
        dy = EM - float(box["bbox_ymax"]) - margin
        assert box["advance_width"] == str(EM), f"{name} 不是一个字框宽"
        figs = ", ".join(
            f"Fig {{ start: [{number(start[0])}, {number(start[1])}], closed: true, segs: &["
            + ", ".join(
                ("Seg::Line([" if len(g) == 2 else "Seg::Cubic([") + ", ".join(map(number, g)) + "])" for g in segs
            )
            + "] }"
            for d in re.findall(r'\sd="([^"]+)"', text)
            for start, segs in figures(d, dy)
            if segs
        )
        lines.append(
            f"    Icon {{ segoe: '\\u{{{code:x}}}', file: \"{name}\", size: {EM}.0, "
            f"paths: &[IconPath {{ evenodd: false, figs: &[{figs}] }}] }},"
        )
    lines.append("];")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(codes)} 个图标 → {OUT}（{OUT.stat().st_size // 1024} KB）")


main()
