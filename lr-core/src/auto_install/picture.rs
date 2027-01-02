// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 自己画界面的安装程序没有真的按钮，只能看画面：最显眼的那一块颜色就是主按钮，字左边的小方框是协议的复选框。
//! 读不出字时（Windows 7，或者系统没有装文字识别）靠它；读得出字时用它看复选框勾没勾上。
use super::Area;

/// 一张截图，RGB
#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 3]>,
}

fn far(a: [u8; 3], b: [u8; 3]) -> i32 {
    (0..3)
        .map(|k| (i32::from(a[k]) - i32::from(b[k])).abs())
        .max()
        .unwrap_or(0)
}

fn vivid(p: [u8; 3]) -> bool {
    let top = p.iter().max().copied().unwrap_or(0);
    let low = p.iter().min().copied().unwrap_or(0);
    top - low >= 60
}

/// 一块连在一起、颜色差不多的区域
struct Patch {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
    count: usize,
    sum: [u64; 3],
}

impl Patch {
    fn w(&self) -> usize {
        self.right - self.left + 1
    }
    fn h(&self) -> usize {
        self.bottom - self.top + 1
    }
    fn color(&self) -> [u8; 3] {
        [0, 1, 2].map(|k| (self.sum[k] / self.count.max(1) as u64) as u8)
    }
}

impl Picture {
    /// 从位图的字节来（每个像素蓝、绿、红、空）
    pub fn from_bgra(w: usize, h: usize, bytes: &[u8]) -> Picture {
        Picture {
            w,
            h,
            px: bytes
                .chunks_exact(4)
                .take(w * h)
                .map(|p| [p[2], p[1], p[0]])
                .collect(),
        }
    }

    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.px[y * self.w + x]
    }

    /// 截到的是不是空的：全是一种颜色
    pub fn blank(&self) -> bool {
        let Some(first) = self.px.first() else {
            return true;
        };
        self.px.iter().step_by(7).all(|p| far(*p, *first) <= 3)
    }

    fn patches(&self, step: i32, only: impl Fn([u8; 3]) -> bool) -> Vec<Patch> {
        let mut seen = vec![false; self.px.len()];
        let mut found = Vec::new();
        let mut queue = Vec::new();
        for start in 0..self.px.len() {
            if seen[start] || !only(self.px[start]) {
                continue;
            }
            seen[start] = true;
            queue.push(start);
            let (x, y) = (start % self.w, start / self.w);
            let mut patch = Patch {
                left: x,
                top: y,
                right: x,
                bottom: y,
                count: 0,
                sum: [0; 3],
            };
            while let Some(at) = queue.pop() {
                let (x, y) = (at % self.w, at / self.w);
                let color = self.px[at];
                patch.left = patch.left.min(x);
                patch.right = patch.right.max(x);
                patch.bottom = patch.bottom.max(y);
                patch.top = patch.top.min(y);
                patch.count += 1;
                for (sum, part) in patch.sum.iter_mut().zip(color) {
                    *sum += u64::from(part);
                }
                let mut visit = |next: usize| {
                    if !seen[next] && only(self.px[next]) && far(self.px[next], color) <= step {
                        seen[next] = true;
                        queue.push(next);
                    }
                };
                if x > 0 {
                    visit(at - 1);
                }
                if x + 1 < self.w {
                    visit(at + 1);
                }
                if y > 0 {
                    visit(at - self.w);
                }
                if y + 1 < self.h {
                    visit(at + self.w);
                }
            }
            found.push(patch);
        }
        found
    }

    /// 像按钮：扁长、差不多填满、里面有字、不在最上面（标题栏、宣传图）
    fn looks_like_button(&self, patch: &Patch, scale: f32) -> bool {
        let (w, h) = (patch.w() as f32, patch.h() as f32);
        let shape = w >= 60.0 * scale
            && w <= self.w as f32 * 0.92
            && (20.0 * scale..=96.0 * scale).contains(&h)
            && (1.6..=14.0).contains(&(w / h));
        if !shape || (patch.top + patch.bottom) as f32 * 0.5 < self.h as f32 * 0.25 {
            return false;
        }
        if (patch.count as f32) < w * h * 0.55 {
            return false;
        }
        // 中间那一段里和底色明显不同的像素：就是字
        let color = patch.color();
        let (x0, x1) = (patch.left + patch.w() / 6, patch.right - patch.w() / 6);
        let (y0, y1) = (patch.top + patch.h() / 5, patch.bottom - patch.h() / 5);
        let mut ink = 0usize;
        let mut all = 0usize;
        for y in y0..=y1 {
            for x in x0..=x1 {
                all += 1;
                ink += usize::from(far(self.at(x, y), color) > 60);
            }
        }
        let part = ink as f32 / all.max(1) as f32;
        (0.02..=0.5).contains(&part)
    }

    /// 主按钮在哪里。先找彩色的；整个窗口都是彩色时，再找和周围颜色明显不同的一块
    pub fn main_button(&self, scale: f32) -> Option<Area> {
        if self.w < 80 || self.h < 60 {
            return None;
        }
        let best = |patches: Vec<Patch>| {
            patches
                .into_iter()
                .filter(|p| self.looks_like_button(p, scale))
                .map(|p| {
                    let low = (p.top + p.bottom) as f32 * 0.5 / self.h as f32;
                    let score = p.w() as f32 * p.h() as f32 * (0.6 + 0.4 * low);
                    (score, p)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, p)| Area::new(p.left as i32, p.top as i32, p.w() as i32, p.h() as i32))
        };
        best(self.patches(24, vivid)).or_else(|| {
            let stands_out = |p: &Patch| {
                let color = p.color();
                let y = (p.top + p.bottom) / 2;
                let left = p.left.checked_sub(4).map(|x| self.at(x, y));
                let right = (p.right + 4 < self.w).then(|| self.at(p.right + 4, y));
                [left, right]
                    .iter()
                    .flatten()
                    .all(|around| far(*around, color) >= 28)
            };
            best(
                self.patches(10, |_| true)
                    .into_iter()
                    .filter(stands_out)
                    .collect(),
            )
        })
    }

    /// 一个小方框：四条边颜色一致，和外面差得明显；里面靠边的一圈要么和外面一样（空心），要么和边一样（实心）。
    /// 返回里面是不是勾上了
    fn box_at(&self, x: usize, y: usize, n: usize) -> Option<bool> {
        // 圆角的两端不看
        let skip = (n / 4).max(3);
        if x < 2 || y < 2 || x + n + 2 >= self.w || y + n + 2 >= self.h {
            return None;
        }
        let edge = self.at(x + n / 2, y);
        let outside = self.at(x + n / 2, y - 2);
        if far(edge, outside) < 48 {
            return None;
        }
        // 边可能有两三个像素宽，往里退一点再看
        let inset = (n / 5).max(3);
        let (mut hollow, mut solid, mut all) = (0usize, 0usize, 0usize);
        for k in (skip..=n - skip).step_by(2) {
            let sides = [
                ((x + k, y), (x + k, y - 2), (x + k, y + inset)),
                ((x + k, y + n), (x + k, y + n + 2), (x + k, y + n - inset)),
                ((x, y + k), (x - 2, y + k), (x + inset, y + k)),
                ((x + n, y + k), (x + n + 2, y + k), (x + n - inset, y + k)),
            ];
            for (on, out, inner) in sides {
                let on = self.at(on.0, on.1);
                // 要更像边，不像外面：边的颜色淡时光看相差多少分不清
                if far(on, edge) > 56
                    || far(on, edge) >= far(on, outside)
                    || far(self.at(out.0, out.1), outside) > 20
                {
                    return None;
                }
                let inner = self.at(inner.0, inner.1);
                all += 1;
                hollow += usize::from(far(inner, outside) <= 40);
                solid += usize::from(far(inner, edge) <= 48);
            }
        }
        // 勾会碰到里面那一圈的几个点
        if solid * 10 >= all * 7 {
            return Some(true);
        }
        if hollow * 10 < all * 6 {
            return None;
        }
        let (mut ink, mut area) = (0usize, 0usize);
        for dy in inset..=n - inset {
            for dx in inset..=n - inset {
                area += 1;
                ink += usize::from(far(self.at(x + dx, y + dy), outside) > 48);
            }
        }
        Some(ink * 100 > area * 8)
    }

    /// 方框右边紧跟着字、左边是空的：文字里碰巧像方框的笔画、装饰图案不会这样
    fn beside_text(&self, x: usize, y: usize, n: usize) -> bool {
        let back = self.at(x + n / 2, y - 2);
        let ink = |from: usize, to: usize| {
            let (mut dark, mut all) = (0usize, 0usize);
            for yy in y..=(y + n).min(self.h - 1) {
                for xx in from..to.min(self.w) {
                    all += 1;
                    dark += usize::from(far(self.at(xx, yy), back) > 48);
                }
            }
            dark as f32 / all.max(1) as f32
        };
        let left = ink(x.saturating_sub(n * 2), x.saturating_sub(3));
        let right = ink(x + n + 4, x + n + 4 + n * 7);
        left <= 0.03 && (0.04..=0.5).contains(&right)
    }

    /// 在这一片里找复选框。已经知道旁边有字（文字识别给的位置）时用它
    pub fn checkbox_in(&self, region: Area, scale: f32) -> Option<(Area, bool)> {
        self.search(region, scale, |_, _, _| true)
    }

    fn search(
        &self,
        region: Area,
        scale: f32,
        fits: impl Fn(usize, usize, usize) -> bool,
    ) -> Option<(Area, bool)> {
        let clamp = |v: i32, top: usize| v.clamp(0, top as i32) as usize;
        let (x0, x1) = (clamp(region.x, self.w), clamp(region.x + region.w, self.w));
        let (y0, y1) = (clamp(region.y, self.h), clamp(region.y + region.h, self.h));
        let (small, large) = ((10.0 * scale) as usize, (24.0 * scale).ceil() as usize);
        // 从大到小：外框和里面的勾都像方框时取外框
        for n in (small..=large).rev() {
            for y in y0..y1.saturating_sub(n) {
                for x in x0..x1.saturating_sub(n) {
                    if let Some(on) = self.box_at(x, y, n).filter(|_| fits(x, y, n)) {
                        let side = n as i32 + 1;
                        return Some((Area::new(x as i32, y as i32, side, side), on));
                    }
                }
            }
        }
        None
    }

    /// 整个窗口下半部分里的复选框
    pub fn checkbox(&self, scale: f32) -> Option<(Area, bool)> {
        let top = self.h as i32 * 2 / 5;
        let region = Area::new(0, top, self.w as i32, self.h as i32 - top);
        self.search(region, scale, |x, y, n| self.beside_text(x, y, n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Canvas(Picture);

    impl Canvas {
        fn new(w: usize, h: usize, color: [u8; 3]) -> Canvas {
            Canvas(Picture {
                w,
                h,
                px: vec![color; w * h],
            })
        }
        fn block(&mut self, x: usize, y: usize, w: usize, h: usize, color: [u8; 3]) -> &mut Self {
            for yy in y..y + h {
                for xx in x..x + w {
                    self.0.px[yy * self.0.w + xx] = color;
                }
            }
            self
        }
        /// 一排像字的竖条
        fn text(&mut self, x: usize, y: usize, n: usize, h: usize, color: [u8; 3]) -> &mut Self {
            for k in 0..n {
                self.block(x + k * (h + 3), y, h / 4, h, color);
                self.block(x + k * (h + 3), y + h / 2, h, h / 6 + 1, color);
            }
            self
        }
        fn frame(&mut self, x: usize, y: usize, n: usize, color: [u8; 3]) -> &mut Self {
            self.block(x, y, n + 1, 1, color)
                .block(x, y + n, n + 1, 1, color)
                .block(x, y, 1, n + 1, color)
                .block(x + n, y, 1, n + 1, color)
        }
    }

    const WHITE: [u8; 3] = [255, 255, 255];
    const ORANGE: [u8; 3] = [255, 128, 0];

    /// 白底，上面一张彩色宣传图，下面一个橙色按钮、一个没勾的协议
    fn page() -> Canvas {
        let mut c = Canvas::new(620, 420, WHITE);
        c.block(0, 0, 620, 90, [30, 120, 230])
            .text(40, 30, 6, 24, WHITE)
            .block(210, 270, 200, 46, ORANGE)
            .text(258, 283, 4, 20, WHITE)
            .frame(30, 386, 14, [150, 150, 150])
            .text(54, 386, 10, 13, [90, 90, 90]);
        c
    }

    #[test]
    fn the_coloured_block_with_text_is_the_button() {
        let found = page().0.main_button(1.0).unwrap();
        assert!(found.near(Area::new(210, 270, 200, 46), 2), "{found:?}");
        // 没有字的色块（装饰条）不算
        let mut c = Canvas::new(620, 420, WHITE);
        c.block(210, 270, 200, 46, ORANGE);
        assert_eq!(c.0.main_button(1.0), None);
        // 进度条太扁
        let mut c = Canvas::new(620, 420, WHITE);
        c.block(40, 300, 300, 6, ORANGE);
        assert_eq!(c.0.main_button(1.0), None);
    }

    #[test]
    fn a_white_button_on_a_coloured_window_is_found_too() {
        let mut c = Canvas::new(620, 420, [20, 90, 200]);
        c.block(210, 300, 200, 46, WHITE)
            .text(258, 313, 4, 20, [20, 90, 200]);
        let found = c.0.main_button(1.0).unwrap();
        assert!(found.near(Area::new(210, 300, 200, 46), 2), "{found:?}");
    }

    #[test]
    fn a_checkbox_and_its_tick_are_seen() {
        let (area, on) = page().0.checkbox(1.0).unwrap();
        assert!(area.near(Area::new(30, 386, 15, 15), 1) && !on, "{area:?}");
        // 勾上：实心的强调色，里面一个白勾
        let mut c = page();
        c.block(30, 386, 15, 15, ORANGE).block(34, 393, 7, 2, WHITE);
        let (area, on) = c.0.checkbox(1.0).unwrap();
        assert!(area.near(Area::new(30, 386, 15, 15), 1) && on, "{area:?}");
        // 勾上：空心框里一个深色的勾
        let mut c = page();
        c.block(34, 391, 3, 6, [40, 40, 40])
            .block(36, 389, 6, 3, [40, 40, 40]);
        assert!(c.0.checkbox(1.0).unwrap().1);
        // 没有复选框的页面
        let mut c = Canvas::new(620, 420, WHITE);
        c.text(54, 386, 10, 13, [90, 90, 90]);
        assert_eq!(c.0.checkbox(1.0), None);
    }

    /// 火绒 6：深色窗口，橙色按钮上是深色的字，复选框是橙色描边、橙色的勾
    #[test]
    fn a_dark_window_with_an_outlined_checkbox_is_read_correctly() {
        const DARK: [u8; 3] = [36, 36, 36];
        const AMBER: [u8; 3] = [222, 132, 4];
        let page = || {
            let mut c = Canvas::new(960, 611, DARK);
            c.block(393, 349, 174, 46, AMBER)
                .text(440, 362, 4, 18, [50, 40, 30])
                // 边框两个像素宽
                .frame(48, 559, 20, AMBER)
                .frame(49, 560, 18, AMBER)
                .text(82, 560, 12, 18, [190, 190, 190]);
            c
        };
        let c = page();
        let main = c.0.main_button(1.5).unwrap();
        assert!(main.near(Area::new(393, 349, 174, 46), 2), "{main:?}");
        let (area, on) = c.0.checkbox(1.5).unwrap();
        assert!(
            area.near(Area::new(48, 559, 21, 21), 2) && !on,
            "{area:?} {on}"
        );
        let mut c = page();
        c.block(53, 568, 3, 5, AMBER)
            .block(55, 570, 3, 4, AMBER)
            .block(57, 566, 6, 3, AMBER);
        assert!(c.0.checkbox(1.5).unwrap().1);
    }

    #[test]
    fn larger_scales_are_measured_in_their_own_pixels() {
        let mut c = Canvas::new(1240, 840, WHITE);
        c.block(420, 540, 400, 92, ORANGE)
            .text(516, 566, 4, 40, WHITE)
            .frame(60, 772, 28, [150, 150, 150])
            .text(108, 772, 10, 26, [90, 90, 90]);
        let found = c.0.main_button(2.0).unwrap();
        assert!(found.near(Area::new(420, 540, 400, 92), 3), "{found:?}");
        let (area, on) = c.0.checkbox(2.0).unwrap();
        assert!(area.near(Area::new(60, 772, 29, 29), 2) && !on, "{area:?}");
    }

    #[test]
    fn an_empty_screenshot_is_noticed() {
        assert!(Canvas::new(50, 50, [0, 0, 0]).0.blank());
        assert!(!page().0.blank());
    }
}
