//! 生成代码（勿手改）：tokens.rs ← tools/extract_tokens.py；anim_accept.rs ← tools/lottie2rs.py；icons.rs ← tools/build_icons.py。
#[allow(clippy::all)]
pub mod anim_accept;
pub mod anim_chevron;
/// ComboBox 下拉箭头（AnimatedChevronDownSmallVisualSource，v16 wip6）
pub mod anim_chevron_down;
pub mod anim_globalnav;
pub mod anim_settings;
pub mod anim_back;
pub mod anim_ring_indeterminate;
pub mod anim_ring_determinate;
#[allow(clippy::all)]
pub mod icons;
/// LetRecovery 用到的其余图标（next-ui/tools/gen_icons.py；补丁 0005）
#[allow(clippy::all)]
pub mod icons_ext;
#[allow(clippy::all)]
pub mod tokens;
use crate::res::StyleDef;
/// 按 x:Key 查样式。样式表 ALL_STYLES 由 tools/extract_tokens.py 生成（主线 STYLES + 各分支清单），新增样式无需改这里。
pub fn style_by_key(k: &str) -> Option<&'static StyleDef> {
    tokens::ALL_STYLES.iter().copied().find(|s| s.key == k)
}
/// 控件的默认样式（隐式样式）：ToggleButton_themeresources.xaml:179（ToggleButton 隐式样式 BasedOn DefaultToggleButtonStyle）；Button_themeresources.xaml:153 `<Style TargetType="Button" BasedOn="{StaticResource DefaultButtonStyle}" />`。
pub fn default_style_for(key: &str) -> Option<&'static StyleDef> {
    match key { "AccentButtonStyle" => Some(&tokens::STYLE_BUTTON_DEFAULT), "ExpanderHeaderDownStyle" | "SettingsExpanderHeaderDownStyle" => Some(&tokens::STYLE_TOGGLEBUTTON_DEFAULT), _ => crate::ext_b::default_style_for(key) }
}
