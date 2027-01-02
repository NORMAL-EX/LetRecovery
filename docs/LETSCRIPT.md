# LetScript：能操作的公告

LetScript 是写在公告里的小脚本语言，用来做评分、投票、问卷、倒计时这类能操作的公告。它写在弹窗公告的正文里，和 Markdown 混着用：

````markdown
---
kind: popup
title: 说说你的看法
end: 2027-03-31
form: rating 1-5; text 500
public: rating
---

用得怎么样？

```letscript
state stars = 0
state words = ""

rating(stars)
if stars > 0 {
    textbox(words, hint: "想说点什么？", lines: 3, max: 500)
}
submit("提交", {rating: stars, text: words}, enabled: stars > 0)
```
````

完整的例子见 [`announcements/_example-survey.md`](../announcements/_example-survey.md)。公告本身怎么写、怎么发布见 [`announcements/README.md`](../announcements/README.md)。

写完先检查一遍，不用装别的东西：

```sh
cargo run -p letscript -- check announcements/你的公告.md
```

它会把每个按钮、选项都点一遍，写错的地方会说是第几行、错在哪里。发布公告的流水线也会检查，没通过就不会发布。

## 它是怎么运行的

**脚本每次刷新界面都从头跑一遍**，跑到哪个控件就显示哪个控件。所以不用写“点了以后把某某显示出来”，直接写条件就行：

```letscript
state open = false
if button("再看看") {
    open = true
}
if open {
    text("这一行点了按钮才出现。")
}
```

- `button(…)` 在被点的那一下返回 `true`，其他时候是 `false`。
- 会变的东西要用 `state` 定义，这样刷新以后还在；普通变量用 `let`，每次重新算。
- `keep` 和 `state` 一样，而且关掉软件再打开也还在，例如记住用户填到一半的内容。

| 写法 | 什么时候重来 |
| --- | --- |
| `let a = 1` | 每次刷新 |
| `state a = 1` | 每次打开公告 |
| `keep a = 1` | 一直记在这台电脑上 |

一条公告里可以写好几段脚本，中间夹着 Markdown；变量和函数是共用的。

## 写法

```letscript
// 这是注释。一行写一句，要写在同一行就用 ; 隔开
let name = "LetRecovery"
let size = 3 * (2 + 1)
let list = ["甲", "乙", "丙"]
let info = {name: "张三", age: 20}

text("{name} 有 {len(list)} 项，第一项是 {list[0]}")
text("{info.name}，{info.age} 岁，最后一项是 {list[-1]}")
```

文字里用 `{ }` 放进算出来的值；要写花括号本身就用 `\{`。标点用中文的也认：`，：（）；`。

### 条件和循环

```letscript
state n = 3
if n > 5 {
    text("大")
} else if n > 2 {
    text("中")
} else {
    text("小")
}

let word = match n {
    1 => "一"
    2, 3 => "二或三"
    else => "很多"
}
text(word)

for item in ["甲", "乙"] {
    text(item)
}
for i, item in ["甲", "乙"] {
    text("{i + 1}. {item}")
}
for i in 1..3 {
    caption("第 {i} 次")
}
```

`if` 和 `match` 也能当成值用。`while`、`break`、`continue` 都有。

### 函数

```letscript
fn stars(n) {
    repeat("★", n) + repeat("☆", 5 - n)
}
fn line(label, value = "没有") {
    row {
        strong(label)
        text(value)
    }
}

line("评分", stars(4))
line("意见")
let long = ["一键重装", "备份"].filter(s => len(s) > 2)
text(long.join("、"))
```

最后一句的值就是函数的结果，也可以用 `return`。`a.f(b)` 和 `f(a, b)` 是一回事，哪个顺手用哪个。

### 运算

| | |
| --- | --- |
| 算术 | `+ - * / %`，`+=` `-=` `*=` `/=` |
| 比较 | `== != < > <= >=` |
| 逻辑 | `and` `or` `not`，或者 `&& \|\| !` |
| 在不在里面 | `"甲" in list` |
| 没有时用另一个 | `info.phone ?? "没填"` |
| 范围 | `1..5`，两头都算 |

取不到的东西是 `none`，不会出错；`none`、`false`、`0`、空的文字和列表都当作“否”。

## 控件

带 ★ 的第一个参数是变量：用户改了以后，变量跟着变。`[ ]` 里的可以不写，写的时候要带名字，如 `lines: 3`。

| 控件 | 说明 |
| --- | --- |
| `title(文字)` `strong(文字)` `text(文字)` | 标题、加粗、正文 |
| `hint(文字)` `caption(文字)` | 灰色的说明、小字 |
| `markdown(文字)` | 一段 Markdown |
| `button(文字, [primary, enabled])` | 按钮；`primary: true` 是蓝色的主要按钮 |
| `link(文字, 网址)` | 链接；不写网址时和按钮一样，点了返回 `true` |
| ★ `checkbox(变量, 文字, [enabled])` | 复选框 |
| ★ `toggle(变量, 文字, [enabled])` | 开关 |
| ★ `radio(变量, 说明, 选项, [enabled])` | 单选；说明可以不写 |
| ★ `chips(变量, 说明, 选项, [enabled])` | 一排按钮，选一个 |
| ★ `select(变量, 说明, 选项, [hint, enabled])` | 下拉框 |
| ★ `checks(变量, 说明, 选项, [enabled])` | 多选；变量是列表 |
| ★ `tabs(变量, 选项)` | 选项卡 |
| ★ `rating(变量, [说明], [enabled])` | 五颗星，变量是 0–5，0 是还没打分 |
| ★ `slider(变量, 最小, 最大, [step, label, enabled])` | 滑块 |
| ★ `number(变量, 最小, 最大, [label, enabled])` | 数字框 |
| ★ `textbox(变量, [label, hint, lines, max, enabled])` | 输入框；`lines` 大于 1 就是多行 |
| `progress(比例)` `spinner(文字)` | 进度条（0–1，不写就一直动）、加载圈 |
| `info(标题, 说明)` `success` `warning` `error` | 四种颜色的提示栏 |
| `tag(文字, 种类)` | 小标签；种类是 `info` `success` `warning` `error` |
| `table(行, [header])` | 表格：`table([["C", "120 GB"]], header: ["分区", "大小"])` |
| `bars(数据, [highlight])` | 横条图，自动算百分比：`bars([["甲", 3], ["乙", 7]])` |
| `steps(列表, 第几步)` | 步骤，从 0 数起 |
| `divider()` `space(高度)` | 分隔线、空白 |

选项写成 `["甲", "乙"]`；要让显示的和存的不一样，写成 `{"a": "甲", "b": "乙"}`，变量里存的是 `a`、`b`。

### 排在一起

```letscript
state a = true
row { button("左"); button("右") }
right { button("靠右的按钮") }
center { caption("居中") }
card {
    strong("卡片")
    hint("里面可以放任何控件")
}
grid(2) {
    column { text("左边"); text("左边第二行") }
    column { checkbox(a, "右边") }
}
expander("展开看看") {
    text("收起来的内容")
}
```

这些都可以写 `gap: 数字` 调间距（`expander` 除外，它可以写 `open: true`）。

## 提交内容

公告开头的 `form` 写明收哪些，用 `;` 隔开。**没写在这里的，服务器一律不收**：

| 写法 | 收什么 |
| --- | --- |
| `rating 1-5` | 1 到 5 的整数 |
| `way 搜索\|朋友推荐\|其他` | 列出来的选项，单选、多选都行 |
| `text 500` | 最多 500 字的文字 |

`public` 写明哪几项可以公布结果，不写就只有你自己看得到。用户写的文字不能公布。

```letscript
state stars = 0
submit("提交", {rating: stars}, enabled: stars > 0, done: "收到了，谢谢！")

if status() == "sent" {
    let votes = results()
    if votes != none {
        text("{votes.total} 人参与，平均 {fixed(votes.fields.rating.average, 1)} 分")
    }
}
```

- `submit(按钮文字, 内容, [enabled, done])` 是一个完整的提交按钮：提交时会显示加载圈，失败会说明原因并可以重试，成功后换成 `done` 的文字。
- `send(内容)` 只提交，不画按钮，配合 `status()` 自己画。
- `status()` 是 `"ready"`、`"sending"`、`"sent"` 或 `"failed"`。交过一次以后，下次打开还是 `"sent"`。
- `results()` 是大家填的结果；还没取到、或者没有公布时是 `none`。`votes.fields.名称.counts["选项"]` 是选了它的人数。

同一台电脑对同一条公告只算一次。除了用户填的内容，只会带上软件版本和界面语言。请在正文里说清楚收了做什么用。

收到的内容在服务器上看：

```sh
cloudpe-api notice                       # 各条公告收到多少
cloudpe-api notice 2027-01-01-survey     # 统计，和最近写的意见
cloudpe-api notice 2027-01-01-survey csv > 结果.csv
cloudpe-api notice 2027-01-01-survey drop <来源>   # 有人刷时，去掉那个来源交的全部
```

## 做别的事

| | |
| --- | --- |
| `open(网址)` | 在浏览器里打开，只能是 `https://` |
| `copy(文字)` | 复制到剪贴板 |
| `message(文字, 种类)` | 在窗口上方显示一条提示 |
| `close()` | 关掉公告，以后不再显示 |
| `later(天数)` | 关掉，过几天再显示 |
| `go(页面)` | 打开软件里的页面：`home` `install` `backup` `download` `tools` `hardware` `settings` `about` |
| `every(秒数)` | 每隔这么久返回一次 `true`，用来做倒计时 |
| `elapsed()` | 公告打开了多少秒 |

脚本只能做这些事：读不到用户的文件，也不能运行程序。

## 现成的函数

| | |
| --- | --- |
| 文字 | `len` `upper` `lower` `trim` `split(文字, 分隔)` `replace(文字, 找, 换成)` `contains` `starts_with` `ends_with` `repeat(文字, 几次)` `slice(文字, 从第几个, 几个)` |
| 数 | `abs` `floor` `ceil` `round(数, 几位)` `sqrt` `pow` `clamp(数, 最小, 最大)` `min` `max` `sum` `avg` |
| 显示 | `fixed(4.56, 1)` → `4.6`，`percent(0.42)` → `42%`，`bytes(1536)` → `1.5 KB`，`str` `num` `kind` |
| 列表 | `map` `filter` `find` `any` `all` `sort` `reverse` `join` `first` `last` `unique` `index_of` `slice` `range(5)`（0 到 4） |
| 改列表 | `push(列表, 值)` `pop(列表)` `insert(列表, 位置, 值)` `remove(列表, 值)` `clear(列表)` |
| 对象 | `keys` `values` `has(对象, 名称)` `remove(对象, 名称)` |
| 日期 | `date()` → `2027-01-01`，`date(none, "M 月 d 日 HH:mm")`，`year` `month` `day` `hour` `weekday`（1 是星期一），`days_until("2027-02-17")`，`now()` |
| 随机 | `random()` 0 到 1，`random(1, 6)`，`shuffle(列表)`；同一次打开里不会变来变去 |

`app` 是软件的信息：`app.version`（如 `1.0.0.1`）、`app.language`（如 `zh-CN`）、`app.dark`（是不是深色）、`app.windows`（内部版本号，如 `26200`）。

## 例子

投票，投完看结果：

```letscript
state pick = ""
let options = ["搜索", "朋友推荐", "其他"]

radio(pick, "你是怎么知道 LetRecovery 的？", options)
submit("投票", {way: pick}, enabled: pick != "")

let votes = results()
if status() == "sent" and votes != none {
    bars(options.map(o => [o, votes.fields.way.counts[o] ?? 0]), highlight: pick)
}
```

一步一步填的问卷，填到一半关掉也不会丢：

```letscript
keep step = 0
keep stars = 0
keep words = ""

steps(["打分", "意见", "完成"], step)
match step {
    0 => rating(stars, "总体打几分？")
    1 => textbox(words, label: "哪里可以更好？", lines: 4, max: 500)
    else => submit("提交", {rating: stars, text: words}, enabled: stars > 0)
}
right {
    if step > 0 and button("上一步") { step -= 1 }
    if step < 2 and button("下一步", primary: true, enabled: stars > 0) { step += 1 }
}
```

倒计时，和只给某些版本看的内容：

```letscript
let left = days_until("2027-02-17")
if left > 0 {
    title("离春节还有 {left} 天")
} else {
    title("春节快乐！")
}

state seconds = 10
if seconds > 0 and every(1) { seconds -= 1 }
if button(if seconds > 0 { "{seconds} 秒后可以关闭" } else { "知道了" }, enabled: seconds == 0) {
    close()
}

if app.windows > 0 and app.windows < 10240 {
    warning("Windows 7/8 用户请注意", "这个版本以后会单独发布。")
}
```

## 译文

公告可以有译文（`名称.en-US.md`），译文有自己的正文和脚本。提交的选项必须和 `form` 里写的一样，所以译文里要用“显示的和存的不一样”的写法：

```letscript
state pick = ""
radio(pick, "How did you hear about us?", {"搜索": "Search", "朋友推荐": "A friend"})
submit("Send", {way: pick}, enabled: pick != "")
```

## 限制

- 只有弹窗公告（`kind: popup`）能写脚本；LetRecovery 1.0.0.1 开始支持，更早的版本不会收到带脚本的公告。
- 一次刷新最多执行 20 万步，函数最多套 48 层，文字最长 64 KB，列表最长 5000 项。超过就停下来，并显示哪一行有问题。
- 出错时，出错之前的内容照常显示，下面有一条说明；错误也会写进用户的日志。
