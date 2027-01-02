---
kind: popup
title: 说说你对 LetRecovery 的看法
end: 2027-03-31
form: rating 1-5; liked 一键重装|系统备份|在线下载|工具箱|界面; trouble 500; contact 100
public: rating, liked
---

用了一段时间，感觉怎么样？说得越具体，改得越快。

```letscript
state stars = 0
state liked = []
state trouble = ""
state contact = ""

let words = ["", "很不满意", "不太满意", "一般", "满意", "非常满意"]

strong("总体打几分？")
rating(stars, words[stars], enabled: status() == "ready")

if status() != "sent" {
    if stars >= 4 {
        checks(liked, "最喜欢哪些功能？", ["一键重装", "系统备份", "在线下载", "工具箱", "界面"])
    } else if stars > 0 {
        textbox(trouble, label: "哪里让你不满意？", hint: "例如：下载到一半会停", lines: 3, max: 500)
    }
    if stars > 0 {
        textbox(contact, label: "想收到回复的话，留个联系方式（可以不填）", hint: "邮箱或 QQ", max: 100)
    }
}

submit("提交", {rating: stars, liked: liked, trouble: trouble, contact: contact}, enabled: stars > 0)

let votes = results()
if status() == "sent" and votes != none {
    divider()
    let score = votes.fields.rating
    caption("已有 {votes.total} 人打分，平均 {fixed(score.average, 1)} 分")
    bars([5, 4, 3, 2, 1].map(n => ["{n} 分", score.counts["{n}"] ?? 0]), highlight: "{stars} 分")
}
```
