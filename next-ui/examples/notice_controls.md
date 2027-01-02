---
title: 脚本里能用的控件
---
```letscript
state on = true
state pick = "乙"
state many = ["乙"]
state level = 40
state words = ""
state stars = 3
tabs(pick, ["甲", "乙", "丙"])
row {
    tag("普通")
    tag("信息", "info")
    tag("成功", "success")
    tag("注意", "warning")
    tag("出错", "error")
}
grid(2) {
    column {
        checkbox(on, "复选框")
        toggle(on, "开关")
        radio(pick, "单选", ["甲", "乙"])
    }
    column {
        select(pick, "下拉", ["甲", "乙", "丙"])
        chips(pick, "按钮式单选", ["甲", "乙", "丙"])
        slider(level, 0, 100, step: 10, label: "滑块：{level}")
    }
}
textbox(words, label: "多行文字", hint: "在这里写", lines: 2)
steps(["下载", "安装", "完成"], 1)
table([["C", "120 GB"], ["D", "1 TB"]], header: ["分区", "大小"])
info("提示", "说明文字。")
card { strong("卡片"); hint("里面可以放任何控件") }
right { button("普通按钮"); button("主要按钮", primary: true) }
```
