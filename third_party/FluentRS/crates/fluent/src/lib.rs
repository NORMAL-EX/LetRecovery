//! fluent —— WinUI 3 (Fluent 2) 视觉与动画复刻（Rust / Win32 / CPU 光栅）。
//! 架构：gen（源码生成的数据，唯一依据）→ res（资源/样式/状态求值）→ geom/canvas/text/lottie（渲染）
//! → controls（控件）→ scene（演示页）→ win32/sys（平台层，所有系统 DLL 运行期加载）。
pub mod anim;
pub mod app;
pub mod i18n;
pub use app::prelude;
pub mod canvas;
pub mod colr;
pub mod controls;
pub mod dwrite;
pub mod gen;
pub mod geom;
pub mod infobar;
pub mod lottie;
pub mod menu;
pub mod nav;
pub mod progress;
pub mod card;
pub mod dialog;
pub mod expander;
pub mod ext;
/// 并行分支（另一个对话）的控件与演示页；主线不改动该目录
pub mod ext_b;
pub mod png;
pub mod res;
pub mod scene;
pub mod scroll;
/// ThemeShadow 投影（DropShadowRecipe）
pub mod shadow;
pub mod text;
pub mod toggle;
pub mod ui;
pub mod vis;
#[cfg(windows)]
pub mod sys;
/// GPU 合成（Direct2D，Windows）
#[cfg(windows)]
pub mod gpu;
#[cfg(windows)]
pub mod win32;
