<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# 公告

LetRecovery (Next) 启动时从服务器读取一次公告，分两种：

- **提示公告**（`tip`）：主页顶部的提示条；主页关掉时显示在“系统安装”页。点关闭或点按钮后算已读。
- **弹窗公告**（`popup`）：对话框，正文是 Markdown。关掉后算已读。一次只弹一条；有任务在进行、欢迎页或其他对话框开着时先等着。

已读的公告记在 `config.json` 的 `read_announcements` 里，不再显示。读不到公告时什么也不提示。PE 里不读取⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

日常发布只需要写 Markdown 文件，见 [announcements/README.md](../announcements/README.md)。下面是接口本身⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 接口

默认地址是 `https://r2.letrecovery.top/LetRecovery/announcements/index.json`（不通时换 `r2.cloud-pe.cn` 上的同一份），由 `.github/workflows/announcements.yml` 生成并上传⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

换成自己的 API：让它对 `GET` 请求返回同样的 JSON，再改 `lr-core/src/branding.rs` 里的 `ANNOUNCEMENTS_URL`（构建时设置环境变量 `LR_BRAND_ANNOUNCEMENTS_URL` 也可以）。客户端没有别的改动。

- 必须是 HTTPS，状态码 200，内容不超过 512 KB。
- 最好带 `Cache-Control: no-cache`，免得 CDN 一直返回旧的。
- 起止时间按响应的 `Date` 头判断，用户电脑的时间不准也没关系。没有 `Date` 头时用本机时间。
- 请求不带用户标识，只有 `User-Agent: LetRecovery/<版本>`。

定制版默认不显示官方公告。需要时用 `LR_BRAND_FEATURE_ANNOUNCEMENTS=true` 打开，并指定自己的地址。

## 格式

完整示例见 [examples/announcements.json](examples/announcements.json)。

```json
{
  "schema_version": 1,
  "announcements": [
    {
      "id": "2026-12-25-fake-builds",
      "kind": "popup",
      "level": "warning",
      "title": "谨防假冒的 LetRecovery",
      "body": "只在 [官网](https://letrecovery.net) 下载。",
      "link": { "text": "打开官网", "url": "https://letrecovery.net" },
      "starts_at": 1798128000,
      "ends_at": 1806508800,
      "translations": {
        "en-US": { "title": "…", "body": "…", "link_text": "…" }
      }
    }
  ]
}
```

| 字段 | 必填 | 说明 |
| --- | --- | --- |
| `id` | 是 | 公告的标识，已读按它记录。字母、数字和 `. _ -`，最长 80 个字符 |
| `kind` | 是 | `tip` 或 `popup` |
| `title` | 是 | 最多 80 字 |
| `body` | 否 | Markdown，最多 20000 字。提示条只取文字 |
| `level` | 否 | `info`（默认）、`success`、`warning`、`critical` |
| `link` | 否 | `text` 是按钮文字，`url` 只认 http、https 和 mailto |
| `starts_at` `ends_at` | 否 | Unix 秒。到 `ends_at` 就不再显示 |
| `languages` | 否 | 只给这些界面语言看 |
| `min_version` `max_version` | 否 | 只给这个范围内的版本看，含两端，按数字逐段比较 |
| `script` | 否 | 正文里有脚本（[LetScript](LETSCRIPT.md)）时写它的版本，现在是 `1`。软件不认识更高的版本，就不显示这一条 |
| `form` | 否 | 收哪些内容，给服务器看的，见下面 |
| `translations` | 否 | 语言代码 → `title`、`body`、`link_text` |

- 顺序就是显示的顺序，最多 50 条。
- 写错的一条只跳过那一条，原因在日志里（`[ANNOUNCEMENT]`）。
- 多出来的字段会被忽略，可以放自己后台要用的内容。
- 以后有不兼容的改动时提高 `schema_version`；客户端不认识的版本会整个忽略。

## 收集内容

带 `form` 的公告可以让用户提交内容。`form` 说明每一项是什么，服务器只收这里写了的：

```json
"form": {
  "fields": {
    "rating": { "type": "number", "min": 1, "max": 5 },
    "way": { "type": "choice", "options": ["搜索", "朋友推荐"] },
    "text": { "type": "text", "max": 500 }
  },
  "public": ["rating", "way"]
}
```

软件和服务器之间的接口（地址由 `LR_BRAND_NOTICE_URL` 决定，默认 `https://api.cloud-pe.cn/v1/notice`）：

| 请求 | 返回 |
| --- | --- |
| `GET ?challenge=1&id=公告` | 一道要算的题：`challenge`、`difficulty`、`expires_in` |
| `POST`，内容是 JSON | `{"ok": true}`，或者 `{"error": "原因"}`。同一台电脑交过了是 409 `already_sent`，当作成功 |
| `GET ?id=公告` | 公布的结果：`{"total": 2, "fields": {"rating": {"average": 4.5, "counts": {"5": 1, "4": 1}}}}`；没有公布时是 404 |

提交的 JSON 有 `protocol`（1）、`id`、`challenge`、`nonce`、`device`、`version`、`language`、`data`。`data` 是一段 JSON 文字，不是对象，这样两边算出来的摘要才一样。`nonce` 要让下面这段文字的 SHA-256 开头至少有 `difficulty` 个二进制的 0：

```text
letrecovery-notice-v1
<challenge>
<id>
<device>
<data 的 SHA-256，十六进制>
<nonce>
```

`device` 是 32 位十六进制，由电脑的标识和公告的标识一起算出来：同一条公告里不变，换一条公告就不同，服务器认不出是同一台电脑。

## 代码

- `desktop/src/core/announcements.rs`：读取、检查、筛选、选语言
- `next-ui/src/app_notice.rs`：提示条与弹窗
- `next-ui/src/markdown.rs`：Markdown 的解析与显示
- `letscript/`：脚本语言，不依赖界面；`next-ui/src/notice_script.rs` 把它接到控件上
- `desktop/src/core/notice_form.rs`、`lr-core/src/notice_form.rs`：提交内容、取结果、记住填过什么
- `tools/announcements/build.py`：把 Markdown 文件合成 JSON，检查规则与客户端一致

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
