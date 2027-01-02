#!/usr/bin/env python3
# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
"""重新生成 next-ui/src/solar_terms_data.rs（二十四节气 2025–2100，北京时间的日期）。

只用标准库：按 VSOP87 截断级数算太阳视黄经，再解出每个节气（黄经每 15° 一个）的时刻。
精度约几十秒；离零点不到 3 分钟的节气会列出来，需要与天文年历核对。
"""
import datetime as dt
import math
from pathlib import Path

L0 = """175347046 0 0;3341656 4.6692568 6283.07585;34894 4.6261 12566.1517;3497 2.7441 5753.3849;3418 2.8289 3.5231;
3136 3.6277 77713.7715;2676 4.4181 7860.4194;2343 6.1352 3930.2097;1324 0.7425 11506.7698;1273 2.0371 529.691;
1199 1.1096 1577.3435;990 5.233 5884.927;902 2.045 26.298;857 3.508 398.149;780 1.179 5223.694;753 2.533 5507.553;
505 4.583 18849.228;492 4.205 775.523;357 2.92 0.067;317 5.849 11790.629;284 1.899 796.298;271 0.315 10977.079;
243 0.345 5486.778;206 4.806 2544.314;205 1.869 5573.143;202 2.458 6069.777;156 0.833 213.299;132 3.411 2942.463;
126 1.083 20.775;115 0.645 0.98;103 0.636 4694.003;102 0.976 15720.839;102 4.267 7.114;99 6.21 2146.17;98 0.68 155.42;
86 5.98 161000.69;85 1.3 6275.96;85 3.67 71430.7;80 1.81 17260.15;79 3.04 12036.46;75 1.76 5088.63;74 3.5 3154.69;
74 4.68 801.82;70 0.83 9437.76;62 3.98 8827.39;61 1.82 7084.9;57 2.78 6286.6;56 4.39 14143.5;56 3.47 6279.55;
52 0.19 12139.55;52 1.33 1748.02;51 0.28 5856.48;49 0.49 1194.45;41 5.37 8429.24;41 2.4 19651.05;39 6.17 10447.39;
37 6.04 10213.29;37 2.57 1059.38;36 1.71 2352.87;36 1.78 6812.77;33 0.59 17789.85;30 0.44 83996.85;30 2.74 1349.87;25 3.16 4690.48"""
L1 = """628331966747 0 0;206059 2.678235 6283.07585;4303 2.6351 12566.1517;425 1.59 3.523;119 5.796 26.298;109 2.966 1577.344;
93 2.59 18849.23;72 1.14 529.69;68 1.87 398.15;67 4.41 5507.55;59 2.89 5223.69;56 2.17 155.42;45 0.4 796.3;36 0.47 775.52;
29 2.65 7.11;21 5.34 0.98;19 1.85 5486.78;19 4.97 213.3;17 2.99 6275.96;16 0.03 2544.31;16 1.43 2146.17;15 1.21 10977.08;
12 2.83 1748.02;12 3.26 5088.63;12 5.27 1194.45;12 2.08 4694;11 0.77 553.57;10 1.3 6286.6;10 4.24 1349.87"""
L2 = """52919 0 0;8720 1.0721 6283.0758;309 0.867 12566.152;27 0.05 3.52;16 5.19 26.3;16 3.68 155.42;10 0.76 18849.23;
9 2.06 77713.77;7 0.83 775.52;5 4.66 1577.34"""
L3 = "289 5.844 6283.076;35 0 0;17 5.49 12566.15"
SERIES = [[tuple(map(float, t.split())) for t in s.replace("\n", "").split(";")] for s in (L0, L1, L2, L3)]
NAMES = "小寒 大寒 立春 雨水 惊蛰 春分 清明 谷雨 立夏 小满 芒种 夏至 小暑 大暑 立秋 处暑 白露 秋分 寒露 霜降 立冬 小雪 大雪 冬至".split()
FIRST, LAST = 2025, 2100


def sun_longitude(jde):
    """太阳视黄经（度）"""
    tau = (jde - 2451545.0) / 365250.0
    earth = sum(sum(a * math.cos(b + c * tau) for a, b, c in terms) * tau ** n for n, terms in enumerate(SERIES)) / 1e8
    t = tau * 10
    # 章动（主要四项）与光行差
    omega = math.radians(125.04452 - 1934.136261 * t)
    sun = math.radians(280.4665 + 36000.7698 * t)
    moon = math.radians(218.3165 + 481267.8813 * t)
    nutation = (-17.20 * math.sin(omega) - 1.32 * math.sin(2 * sun) - 0.23 * math.sin(2 * moon) + 0.21 * math.sin(2 * omega)) / 3600
    anomaly = math.radians(357.52911 + 35999.05029 * t)
    radius = 1.000140 - 0.016708 * math.cos(anomaly) - 0.000141 * math.cos(2 * anomaly)
    return (math.degrees(earth) + 180 - 0.09033 / 3600 + nutation - 20.4898 / 3600 / radius) % 360


def delta_t(year):
    """力学时与世界时之差（秒）：近几年约 69 秒，以后按缓慢增长估计"""
    return 69.2 + 0.25 * max(0, year - 2026) + 0.004 * max(0, year - 2026) ** 2


def moment(year, index):
    """这一年第 index 个节气（0 = 小寒）的北京时间"""
    target = (285 + 15 * index) % 360
    jde = 2451545.0 + (year - 2000) * 365.2422 + 5.5 + 15.2184 * index
    for _ in range(30):
        off = (target - sun_longitude(jde) + 180) % 360 - 180
        jde += off * 365.2422 / 360
        if abs(off) < 1e-8:
            break
    seconds = (jde - 2440587.5) * 86400 - delta_t(year)
    return dt.datetime(1970, 1, 1) + dt.timedelta(seconds=seconds, hours=8)


def main():
    rows, close = [], []
    for year in range(FIRST, LAST + 1):
        days = []
        for index in range(24):
            at = moment(year, index)
            assert at.year == year and at.month == index // 2 + 1, (year, NAMES[index], at)
            days.append(at.day)
            midnight = min(at.hour * 60 + at.minute, 1440 - at.hour * 60 - at.minute)
            if midnight < 3:
                close.append(f"{year} {NAMES[index]} {at:%m-%d %H:%M:%S}")
        rows.append(days)
    base = [min(r[i] for r in rows) for i in range(24)]
    assert max(r[i] - base[i] for r in rows for i in range(24)) <= 3
    out = [
        "// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。",
        "// 由 next-ui/tools/gen_solar_terms.py 生成，请勿手改。",
        "//",
        "// 二十四节气的日期（北京时间）。第 i 个节气在 i / 2 + 1 月；日期 = EARLIEST[i] + YEARS 里对应的数字。",
        f"pub(crate) const FIRST_YEAR: i32 = {FIRST};",
        "pub(crate) const EARLIEST: [u8; 24] = [",
        "    " + ", ".join(map(str, base[:12])) + ",",
        "    " + ", ".join(map(str, base[12:])) + ",",
        "];",
        f"pub(crate) static YEARS: [&[u8; 24]; {len(rows)}] = [",
    ]
    cells = ['b"' + "".join(str(r[i] - base[i]) for i in range(24)) + '"' for r in rows]
    for i in range(0, len(cells), 3):
        out.append("    " + ", ".join(cells[i:i + 3]) + ",")
    out.append("];")
    Path(__file__).resolve().parent.parent.joinpath("src", "solar_terms_data.rs").write_text("\n".join(out) + "\n", encoding="utf-8")
    print("离零点不到 3 分钟，需要核对：", close or "无")


if __name__ == "__main__":
    main()
