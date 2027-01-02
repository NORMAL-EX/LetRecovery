# 发布公告

在这个文件夹里新建一个 `.md` 文件，提交到 `main` 就会发布。改文件会更新公告，删文件会撤下公告。

LetRecovery 启动时读取一次。用户关掉一条公告后，这台电脑上不会再显示它。

## 写法

文件名就是公告的标识，建议以日期开头，例如 `2026-12-25-fake-builds.md`：

```markdown
---
kind: popup
level: warning
title: 谨防假冒的 LetRecovery
start: 2026-12-25
end: 2027-03-31
link: https://letrecovery.net
link_text: 打开官网
---

这里写正文，支持 **Markdown**。
```

| 设置 | 说明 |
| --- | --- |
| `kind` | 必填。`tip` 是页面顶部的提示条，`popup` 是弹窗 |
| `title` | 必填，最多 80 字 |
| `level` | `info`（默认）、`success`、`warning`、`critical`，决定提示条的颜色和图标 |
| `start` `end` | 开始和结束，北京时间，写成 `2026-12-25` 或 `2026-12-25 18:00`。不写就一直显示 |
| `link` `link_text` | 附带的按钮。点了会打开网页，并算作已读 |
| `languages` | 只给这些界面语言看，用逗号分隔，如 `zh-CN, zh-TW` |
| `min_version` `max_version` | 只给这个范围内的版本看（含两端），如 `max_version: 1.0.0.1` |

- 弹窗的正文支持标题、粗体、斜体、删除线、列表、任务列表、引用、代码、表格、链接。不支持 HTML，图片显示成链接。
- 提示条只有一行，正文里的格式会去掉。写短一点。
- 内容改动较大、想让看过的人再看一次时，换一个文件名。

## 评分、投票、问卷

弹窗的正文里可以写脚本，做成能操作的公告：打分、投票、多步问卷、倒计时。例子见 [`_example-survey.md`](_example-survey.md)，写法见 [docs/LETSCRIPT.md](../docs/LETSCRIPT.md)。

| 设置 | 说明 |
| --- | --- |
| `form` | 收哪些内容，如 `rating 1-5; way 搜索\|朋友推荐; text 500`。没写在这里的服务器不收 |
| `public` | 哪几项可以公布结果，如 `rating, way`。用户写的文字不能公布 |

带脚本的公告只给 1.0.0.1 以后的版本看，不用自己写 `min_version`。

## 翻译

正文默认是简体中文，繁体中文会自动转换。其他语言另写一个文件，文件名加上语言代码，如 `2026-12-25-fake-builds.en-US.md`：

```markdown
---
title: Beware of fake LetRecovery builds
link_text: Open the website
---

The body goes here.
```

没有对应译文时显示英文，英文也没有就显示中文。

## 先写着，不发布

文件名以下划线开头的不会发布，例如 `_draft.md`。

提交前可以先检查：

```bash
python tools/announcements/build.py --check
# 有脚本的再加上这一句：把每个按钮和选项都点一遍
cargo run -p letscript -- check announcements/*.md
```

接口格式和换成自己的 API 的方法见 [docs/ANNOUNCEMENTS.md](../docs/ANNOUNCEMENTS.md)。
