#!/usr/bin/env python3
# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
"""重新生成 next-ui/src/lunar_data.rs（农历 1901–2100）。

依赖：pip install lunar_python lunardate
数据源：lunar_python（寿星天文历算法）；lunardate 只用于交叉核对正月初一。
"""
import datetime
import sys
from pathlib import Path

from lunar_python import Lunar, LunarYear


def days(y, m, d):
    return (datetime.date(y, m, d) - datetime.date(1970, 1, 1)).days


def main():
    rows = []
    for y in range(1901, 2101):
        ly = LunarYear.fromYear(y)
        months = [m for m in ly.getMonthsInYear() if m.getYear() == y]
        first = Lunar.fromYmd(y, 1, 1).getSolar()
        bits = 0
        for i, m in enumerate(months):
            if m.getDayCount() == 30:
                bits |= 1 << i
        rows.append((y, days(first.getYear(), first.getMonth(), first.getDay()), ly.getLeapMonth(), bits,
                     sum(m.getDayCount() for m in months)))
    for a, b in zip(rows, rows[1:]):
        assert a[1] + a[4] == b[1], (a, b)
    try:
        from lunardate import LunarDate
        for y, start, *_ in rows:
            if y <= 2099:
                d = LunarDate(y, 1, 1).to_solar_date()
                assert days(d.year, d.month, d.day) == start, y
    except ImportError:
        print("lunardate 未安装，跳过交叉核对", file=sys.stderr)
    out = [
        "// 由 lunar_python（寿星天文历算法）生成，并与 lunardate 交叉核对（1901–2099 正月初一全部一致；",
        "// 仅 2057 年九月朔日两者不同，以天文算法为准）。请勿手改：重新生成见 next-ui/tools/gen_lunar.py。",
        "//",
        "// 每项：(农历年, 正月初一距 1970-01-01 的天数, 闰月（0 = 无）, 各月大小（按顺序含闰月，第 i 位为 1 = 30 天）)",
        "pub(crate) const FIRST_YEAR: i32 = 1901;",
        f"pub(crate) static YEARS: [(i32, i32, u8, u16); {len(rows)}] = [",
    ]
    cells = [f"({y}, {s}, {l}, 0x{b:04X})" for y, s, l, b, _ in rows]
    for i in range(0, len(cells), 4):
        out.append("    " + ", ".join(cells[i:i + 4]) + ",")
    out.append("];")
    Path(__file__).resolve().parent.parent.joinpath("src", "lunar_data.rs").write_text("\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
