// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 内嵌的 Win11 风格 emoji：Microsoft Fluent Emoji 的 Color 版 SVG（MIT 许可，见 `assets/emoji/LICENSE`），
//! gzip 压缩成 svgz 后编进程序，运行时用 resvg 按实际像素渲染，任何 DPI 下都清晰，不依赖系统 emoji 字体
//! （Win7、Win10 和 PE 里没有这套字形）。
use tiny_skia::{Pixmap, Transform};

macro_rules! emojis {
    ($($name:ident => $file:literal),+ $(,)?) => {
        /// 可用的 emoji
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Emoji { $($name),+ }
        impl Emoji {
            /// 压缩后的 SVG 数据
            pub fn svgz(self) -> &'static [u8] {
                match self { $(Emoji::$name => include_bytes!(concat!("../assets/emoji/", $file, ".svgz"))),+ }
            }
            /// 全部 emoji（预览与测试用）
            pub const ALL: &'static [Emoji] = &[$(Emoji::$name),+];
        }
    };
}

emojis! {
    PartyPopper => "party_popper",
    RedEnvelope => "red_envelope",
    RedPaperLantern => "red_paper_lantern",
    Firecracker => "firecracker",
    MoonCake => "moon_cake",
    Dragon => "dragon",
    MilkyWay => "milky_way",
    Fireworks => "fireworks",
    ChristmasTree => "christmas_tree",
    RedApple => "red_apple",
    WrappedGift => "wrapped_gift",
    JackOLantern => "jack-o-lantern",
    Turkey => "turkey",
    HatchingChick => "hatching_chick",
    HeartWithRibbon => "heart_with_ribbon",
    Bouquet => "bouquet",
    Necktie => "necktie",
    Balloon => "balloon",
    CarpStreamer => "carp_streamer",
    JapaneseDolls => "japanese_dolls",
    TanabataTree => "tanabata_tree",
    MoonViewing => "moon_viewing_ceremony",
    PineDecoration => "pine_decoration",
    Kite => "kite",
    FullMoon => "full_moon",
    Lotus => "lotus",
    Books => "books",
    Tulip => "tulip",
    HammerAndWrench => "hammer_and_wrench",
    PerformingArts => "performing_arts",
    Dove => "dove",
    SheafOfRice => "sheaf_of_rice",
    Bell => "bell",
    UpsideDownFace => "upside-down_face",
    WhiteFlag => "white_flag",
    Sunrise => "sunrise",
    Sun => "sun",
    // 下面几个是本项目自己画的，用在主页提示和纪念日
    Snowflake => "snowflake",
    AlarmClock => "alarm_clock",
    Hourglass => "hourglass",
    Broom => "broom",
    Laptop => "laptop",
    HandLens => "hand_lens",
    CrescentMoon => "crescent_moon",
    ClinkingGlasses => "clinking_glasses",
    StatueOfLiberty => "statue_of_liberty",
    Crown => "crown",
    Pancakes => "pancakes",
    MusicalNotes => "musical_notes",
    Blossom => "blossom",
    Shamrock => "shamrock",
    TeacupWithoutHandle => "teacup_without_handle",
    Kimono => "kimono",
    BowlWithSpoon => "bowl_with_spoon",
    MapleLeaf => "maple_leaf",
    SantaClaus => "santa_claus",
    Handshake => "handshake",
    WritingHand => "writing_hand",
}

/// 程序图标（assets/logo.svg），关于页用
pub const LOGO_SVG: &[u8] = include_bytes!("../../assets/logo.svg");

/// 把 SVG（可为 svgz）渲染成 size×size 像素的预乘 RGBA 位图，内容按比例居中
pub fn render_svg(data: &[u8], size: u32) -> Option<Pixmap> {
    let size = size.clamp(1, 2048);
    // 图标是从网上下载的：里面引用的外部文件一律不读。默认会按路径打开，写成网络共享的地址还会连过去
    let mut options = resvg::usvg::Options::default();
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    let tree = resvg::usvg::Tree::from_data(data, &options).ok()?;
    let ts = tree.size();
    let (w, h) = (ts.width(), ts.height());
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let k = size as f32 / w.max(h);
    let (dx, dy) = ((size as f32 - w * k) * 0.5, (size as f32 - h * k) * 0.5);
    let mut pm = Pixmap::new(size, size)?;
    resvg::render(
        &tree,
        Transform::from_row(k, 0.0, 0.0, k, dx, dy),
        &mut pm.as_mut(),
    );
    Some(pm)
}

pub fn render(e: Emoji, size: u32) -> Option<Pixmap> {
    render_svg(e.svgz(), size)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_emoji_renders_with_visible_pixels() {
        for &e in Emoji::ALL {
            let pm = render(e, 48).unwrap_or_else(|| panic!("{e:?} failed to render"));
            let opaque = pm.data().chunks(4).filter(|p| p[3] > 0).count();
            assert!(opaque > 48 * 48 / 10, "{e:?} is nearly empty ({opaque} px)");
        }
    }
    #[test]
    fn logo_renders() {
        assert!(render_svg(LOGO_SVG, 64).is_some());
    }
}
