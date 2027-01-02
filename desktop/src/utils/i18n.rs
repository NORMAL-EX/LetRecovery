// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 国际化（i18n）模块
//!
//! 提供多语言支持，包括：
//! - 从 `{软件运行目录}/bin/lang` 目录加载语言文件（不存在则回退旧位置 `{软件运行目录}/lang`）
//! - 支持运行时切换语言
//! - 语言设置持久化到配置文件
//! - 高性能翻译查找

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

use super::path::{get_bin_dir, get_exe_dir};

/// Keep the release catalogs in the executable so language availability does not depend on the
/// packaging layout. Files in `bin/lang` remain optional user overrides.
const EMBEDDED_LANGUAGE_CATALOGS: [(&str, &str); 5] = [
    (
        "en-US",
        include_str!("../../../assets/release/lang/en-US.json"),
    ),
    (
        "ja-JP",
        include_str!("../../../assets/release/lang/ja-JP.json"),
    ),
    (
        "ko-KR",
        include_str!("../../../assets/release/lang/ko-KR.json"),
    ),
    (
        "fr-FR",
        include_str!("../../../assets/release/lang/fr-FR.json"),
    ),
    (
        "de-DE",
        include_str!("../../../assets/release/lang/de-DE.json"),
    ),
];

/// 语言文件结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageFile {
    /// 语言显示名称（如 "English (United States)"）
    pub language: String,
    /// 翻译作者
    pub author: String,
    /// 翻译数据映射（原文 -> 译文）
    pub data: HashMap<String, String>,
}

/// 可用语言信息
#[derive(Debug, Clone)]
pub struct LanguageInfo {
    /// 语言代码（如 "en-US"，来自文件名）
    pub code: String,
    /// 语言显示名称
    pub display_name: String,
    /// 翻译作者
    pub author: String,
}

/// 全局翻译管理器
struct I18nManager {
    /// 当前语言代码
    current_language: String,
    /// 当前翻译表
    translations: HashMap<String, String>,
    /// Translations for text owned by the live v4 catalogue, replaced on each successful refresh.
    catalogue_translations: HashMap<String, HashMap<String, String>>,
    /// 可用语言列表缓存
    available_languages: Vec<LanguageInfo>,
}

impl I18nManager {
    fn new() -> Self {
        Self {
            current_language: String::from("zh-CN"),
            translations: HashMap::new(),
            catalogue_translations: HashMap::new(),
            available_languages: Vec::new(),
        }
    }
}

/// 全局翻译管理器实例
static I18N_MANAGER: OnceLock<RwLock<I18nManager>> = OnceLock::new();

pub const DPRK_EASTER_EGG_LANGUAGE: &str = "ko-KP";
pub const DPRK_EASTER_EGG_SLOGAN: &str = "김정은장군 만세!";

pub fn is_dprk_easter_egg_language(language_code: &str) -> bool {
    language_code.eq_ignore_ascii_case(DPRK_EASTER_EGG_LANGUAGE)
}

/// 获取语言文件目录路径（优先 bin/lang，不存在则回退 exe 同级 lang，兼容旧包）
pub fn get_lang_dir() -> PathBuf {
    let in_bin = get_bin_dir().join("lang");
    if in_bin.exists() {
        in_bin
    } else {
        get_exe_dir().join("lang")
    }
}

/// 初始化国际化系统
///
/// # Arguments
/// * `language_code` - 要加载的语言代码（如 "zh-CN", "en-US"）
///   如果为 "zh-CN" 或空，则使用内置的简体中文
pub fn init(language_code: &str) {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    {
        let mut guard = manager.write();

        // 刷新可用语言列表
        guard.available_languages = scan_available_languages();

        // 加载指定语言
        load_language_internal(&mut guard, language_code);
    }

    // 界面里的文字也用这里的译文。上面的锁这时已经放开
    next_ui::i18n::connect(translate, &current_language());
}

/// 内部加载语言函数
fn load_language_internal(manager: &mut I18nManager, language_code: &str) {
    // 简体中文使用空翻译表（直接显示原文）
    if language_code.is_empty() || language_code == "zh-CN" {
        manager.current_language = String::from("zh-CN");
        manager.translations.clear();
        log::info!("语言设置为简体中文（内置）");
        return;
    }

    if is_dprk_easter_egg_language(language_code) {
        manager.current_language = DPRK_EASTER_EGG_LANGUAGE.to_string();
        manager.translations.clear();
        log::info!("已启用朝鲜文彩蛋语言");
        return;
    }

    // Traditional Chinese is built in through the Windows NLS character mapping used by
    // `translate`.  An optional zh-TW.json can still override individual phrases for custom
    // terminology, but the language remains complete when that external file is absent.
    if language_code.eq_ignore_ascii_case("zh-TW") {
        manager.current_language = String::from("zh-TW");
        manager.translations.clear();
        let lang_file = get_lang_dir().join("zh-TW.json");
        if let Ok(content) = std::fs::read_to_string(&lang_file) {
            match serde_json::from_str::<LanguageFile>(&content) {
                Ok(language) => manager.translations = language.data,
                Err(error) => log::warn!(
                    "解析繁體中文覆写文件失败: {} - {}，继续使用内置繁體中文",
                    lang_file.display(),
                    error
                ),
            }
        }
        log::info!("语言设置为繁體中文（内置 Windows NLS 转换）");
        return;
    }

    // 尝试加载语言文件
    let lang_dir = get_lang_dir();
    let lang_file = lang_dir.join(format!("{}.json", language_code));

    if !lang_file.exists() {
        if apply_language_fallback(manager, language_code) {
            log::warn!("语言文件不存在: {}，使用程序内置翻译", lang_file.display());
        } else {
            log::warn!("语言文件不存在: {}，使用简体中文", lang_file.display());
        }
        return;
    }

    match std::fs::read_to_string(&lang_file) {
        Ok(content) => match serde_json::from_str::<LanguageFile>(&content) {
            Ok(mut lang_data) => {
                merge_embedded_fallback(language_code, &mut lang_data);
                manager.current_language = language_code.to_string();
                manager.translations = lang_data.data;
                log::info!(
                    "已加载语言: {} ({}) - 作者: {}",
                    lang_data.language,
                    language_code,
                    lang_data.author
                );
            }
            Err(e) => {
                if apply_language_fallback(manager, language_code) {
                    log::warn!(
                        "解析语言文件失败: {} - {}，使用程序内置翻译",
                        lang_file.display(),
                        e
                    );
                } else {
                    log::warn!(
                        "解析语言文件失败: {} - {}，使用简体中文",
                        lang_file.display(),
                        e
                    );
                }
            }
        },
        Err(e) => {
            if apply_language_fallback(manager, language_code) {
                log::warn!(
                    "读取语言文件失败: {} - {}，使用程序内置翻译",
                    lang_file.display(),
                    e
                );
            } else {
                log::warn!(
                    "读取语言文件失败: {} - {}，使用简体中文",
                    lang_file.display(),
                    e
                );
            }
        }
    }
}

fn use_builtin_chinese(manager: &mut I18nManager) {
    manager.current_language = String::from("zh-CN");
    manager.translations.clear();
}

fn embedded_language(language_code: &str) -> Option<LanguageFile> {
    let (_, content) = EMBEDDED_LANGUAGE_CATALOGS
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(language_code))?;
    serde_json::from_str(content).ok()
}

fn load_embedded_language(manager: &mut I18nManager, language_code: &str) -> bool {
    let Some(language) = embedded_language(language_code) else {
        return false;
    };
    manager.current_language = language_code.to_string();
    manager.translations = language.data;
    true
}

/// Missing or malformed external catalogs use the executable catalog when one is supported.
fn apply_language_fallback(manager: &mut I18nManager, language_code: &str) -> bool {
    if load_embedded_language(manager, language_code) {
        true
    } else {
        use_builtin_chinese(manager);
        false
    }
}

fn merge_embedded_fallback(language_code: &str, external: &mut LanguageFile) {
    let Some(embedded) = embedded_language(language_code) else {
        return;
    };

    let mut merged = embedded.data;
    merged.extend(std::mem::take(&mut external.data));
    external.data = merged;
}

fn upsert_language_info(languages: &mut Vec<LanguageInfo>, language: LanguageInfo) {
    if let Some(existing) = languages
        .iter_mut()
        .find(|existing| existing.code.eq_ignore_ascii_case(&language.code))
    {
        *existing = language;
    } else {
        languages.push(language);
    }
}

/// 切换语言
///
/// # Arguments
/// * `language_code` - 目标语言代码
pub fn switch_language(language_code: &str) {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    let mut guard = manager.write();
    load_language_internal(&mut guard, language_code);
}

/// 获取当前语言代码
pub fn current_language() -> String {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    let guard = manager.read();
    guard.current_language.clone()
}

/// 翻译字符串
///
/// 如果当前语言有对应翻译，返回翻译后的字符串；
/// 否则返回原字符串。
///
/// # Arguments
/// * `text` - 要翻译的原文
///
/// # Returns
/// 翻译后的字符串，或原字符串
pub fn translate(text: &str) -> String {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    let guard = manager.read();

    translate_internal(&guard, text)
}

/// Replace the optional server-provided translations for strings from the v4 catalogue.
///
/// This table is deliberately separate from application translations: it only participates in
/// `translate_catalogue`, so the server cannot override unrelated UI messages.
pub fn set_catalogue_translations(translations: HashMap<String, HashMap<String, String>>) {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    manager.write().catalogue_translations = translations;
}

/// Translate a display string supplied by the live v4 catalogue. Server values take precedence
/// for this catalogue-only surface, with the bundled language file remaining a compatibility
/// fallback for older servers and incomplete translation tables.
pub fn translate_catalogue(text: &str) -> String {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    let guard = manager.read();
    translate_catalogue_internal(&guard, text)
}

fn translate_catalogue_internal(manager: &I18nManager, text: &str) -> String {
    if is_dprk_easter_egg_language(&manager.current_language) {
        return DPRK_EASTER_EGG_SLOGAN.to_string();
    }
    if manager.current_language == "zh-CN" {
        return text.to_string();
    }
    if let Some(translated) = manager
        .catalogue_translations
        .get(text)
        .and_then(|locales| {
            locales
                .iter()
                .find(|(locale, _)| locale.eq_ignore_ascii_case(&manager.current_language))
                .map(|(_, value)| value)
        })
    {
        return translated.clone();
    }
    translate_internal(manager, text)
}

fn translate_internal(manager: &I18nManager, text: &str) -> String {
    lr_core::branding::rebrand(translate_internal_unbranded(manager, text))
}

fn translate_internal_unbranded(manager: &I18nManager, text: &str) -> String {
    if is_dprk_easter_egg_language(&manager.current_language) {
        return DPRK_EASTER_EGG_SLOGAN.to_string();
    }

    // 简体中文直接使用源字符串。
    if manager.current_language == "zh-CN" {
        return text.to_string();
    }

    if let Some(translated) = manager.translations.get(text) {
        return translated.clone();
    }

    if manager.current_language.eq_ignore_ascii_case("zh-TW") {
        return lr_core::traditional_chinese::to_traditional_chinese(text);
    }

    text.to_string()
}

/// 扫描可用语言
///
/// 扫描 lang 目录下的所有有效语言文件
pub fn scan_available_languages() -> Vec<LanguageInfo> {
    let mut languages = Vec::new();

    // 始终添加简体中文作为内置语言
    languages.push(LanguageInfo {
        code: String::from("zh-CN"),
        display_name: String::from("简体中文 - 中华人民共和国"),
        author: String::from("内置"),
    });
    languages.push(LanguageInfo {
        code: String::from("zh-TW"),
        display_name: String::from("繁體中文 - 中國台灣"),
        author: String::from("LetRecovery / Windows NLS"),
    });
    languages.push(LanguageInfo {
        code: DPRK_EASTER_EGG_LANGUAGE.to_string(),
        display_name: String::from("조선말 - 조선민주주의인민공화국"),
        author: String::from("LetRecovery Easter Egg"),
    });

    for (code, _) in EMBEDDED_LANGUAGE_CATALOGS {
        if let Some(language) = embedded_language(code) {
            languages.push(LanguageInfo {
                code: code.to_string(),
                display_name: language.language,
                author: language.author,
            });
        }
    }

    let lang_dir = get_lang_dir();
    if !lang_dir.exists() {
        languages[2..].sort_by(|a, b| a.display_name.cmp(&b.display_name));
        return languages;
    }

    // 读取目录中的所有json文件
    let entries = match std::fs::read_dir(&lang_dir) {
        Ok(e) => e,
        Err(e) => {
            log::warn!("无法读取语言目录: {} - {}", lang_dir.display(), e);
            languages[2..].sort_by(|a, b| a.display_name.cmp(&b.display_name));
            return languages;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();

        // 只处理json文件
        if path.extension().map(|e| e != "json").unwrap_or(true) {
            continue;
        }

        // 从文件名提取语言代码
        let code = match path.file_stem().and_then(|s| s.to_str()) {
            Some(c) => c.to_string(),
            None => continue,
        };

        // 两种中文都已作为内置语言添加；同名文件只作为运行时词汇覆盖。
        if code.eq_ignore_ascii_case("zh-CN") || code.eq_ignore_ascii_case("zh-TW") {
            continue;
        }

        // 尝试读取并解析语言文件
        match std::fs::read_to_string(&path) {
            Ok(content) => match serde_json::from_str::<LanguageFile>(&content) {
                Ok(lang_data) => {
                    upsert_language_info(
                        &mut languages,
                        LanguageInfo {
                            code,
                            display_name: lang_data.language,
                            author: lang_data.author,
                        },
                    );
                }
                Err(e) => {
                    log::debug!("解析语言文件失败: {} - {}", path.display(), e);
                }
            },
            Err(e) => {
                log::debug!("读取语言文件失败: {} - {}", path.display(), e);
            }
        }
    }

    // 按显示名称排序（内置简体、繁体中文保持在前两位）
    languages[2..].sort_by(|a, b| a.display_name.cmp(&b.display_name));

    languages
}

/// 获取可用语言列表
///
/// 返回缓存的语言列表，如果需要刷新请调用 `refresh_available_languages()`
pub fn get_available_languages() -> Vec<LanguageInfo> {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    let guard = manager.read();
    guard.available_languages.clone()
}

/// 刷新可用语言列表
pub fn refresh_available_languages() {
    let manager = I18N_MANAGER.get_or_init(|| RwLock::new(I18nManager::new()));
    let mut guard = manager.write();
    guard.available_languages = scan_available_languages();
}

/// 翻译并按顺序填充参数。
///
/// 先翻译模板 `text`，再把译文中出现的每个 `{}` 依次替换为 `args` 中的参数。
///
/// 由于 Rust 的 `format!` 要求格式串为编译期字面量，无法对运行期得到的译文直接格式化，
/// 因此这里采用顺序替换 `{}` 的方式实现参数插值。调用方需保证：
/// - 模板（即翻译表的 key）与译文中 `{}` 的数量、顺序一致，且与参数个数一致；
/// - 形如 `{:.1}`、`{:?}`、`{:x}` 等带格式说明的占位符，应在调用 `tr!` 之前
///   先用 `format!` 预格式化为普通字符串再作为参数传入（模板里统一写成 `{}`）。
///
/// 若参数不足以填满所有 `{}`，多余的占位符将原样保留。
pub fn translate_with_args(text: &str, args: &[String]) -> String {
    let translated = translate(text);
    let mut result = String::with_capacity(translated.len());
    let mut rest = translated.as_str();
    let mut iter = args.iter();

    while let Some(pos) = rest.find("{}") {
        result.push_str(&rest[..pos]);
        match iter.next() {
            Some(arg) => result.push_str(arg),
            None => result.push_str("{}"),
        }
        rest = &rest[pos + 2..];
    }
    result.push_str(rest);
    result
}

/// 翻译宏
///
/// 用于在代码中方便地进行文本翻译。
///
/// # Examples
/// ```
/// // 直接翻译字面量
/// let text = tr!("你好");
/// // 带参数：模板用 `{}` 占位，先翻译再按顺序填参
/// let formatted = tr!("欢迎使用 {}", "LetRecovery");
/// // 带格式说明的值需先预格式化为字符串再传入
/// let formatted_size = format!("{:.1}", 12.34_f64);
/// let size = tr!("已用 {} GB", formatted_size);
/// ```
#[macro_export]
macro_rules! tr {
    // 简单翻译
    ($text:expr) => {
        $crate::utils::i18n::translate($text)
    };
    // 带参数的翻译：先翻译模板，再按顺序把译文中的 `{}` 替换为各参数（参数需实现 Display）
    ($text:expr, $($arg:expr),+ $(,)?) => {
        $crate::utils::i18n::translate_with_args(
            $text,
            &[$(format!("{}", $arg)),+],
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<String> {
        let mut placeholders = Vec::new();
        let mut remaining = text;
        while let Some(open) = remaining.find('{') {
            let after_open = &remaining[open..];
            let Some(close) = after_open.find('}') else {
                break;
            };
            placeholders.push(after_open[..=close].to_string());
            remaining = &after_open[close + 1..];
        }
        placeholders
    }

    #[test]
    fn test_translate_no_translation() {
        init("zh-CN");
        assert_eq!(translate("测试文本"), "测试文本");
    }

    #[test]
    fn test_default_language() {
        init("");
        assert_eq!(current_language(), "zh-CN");
    }

    #[test]
    fn traditional_chinese_is_built_in_and_translates_missing_catalog_keys() {
        assert_eq!(
            lr_core::traditional_chinese::to_traditional_chinese("系统安装与网络设置"),
            "系統安裝與網路設定"
        );
        let languages = scan_available_languages();
        assert!(languages.iter().any(|language| {
            language.code == "zh-TW" && language.display_name == "繁體中文 - 中國台灣"
        }));
    }

    #[test]
    fn dprk_easter_egg_replaces_every_translated_label() {
        let mut manager = I18nManager::new();
        load_language_internal(&mut manager, DPRK_EASTER_EGG_LANGUAGE);
        assert_eq!(
            translate_internal(&manager, "系统安装"),
            DPRK_EASTER_EGG_SLOGAN
        );
        assert_eq!(
            translate_internal(&manager, "任意未收录文案"),
            DPRK_EASTER_EGG_SLOGAN
        );
        assert!(scan_available_languages()
            .iter()
            .any(|language| language.code == DPRK_EASTER_EGG_LANGUAGE));
    }

    #[test]
    fn server_catalogue_translation_overrides_bundle_and_falls_back_when_missing() {
        let mut manager = I18nManager::new();
        load_language_internal(&mut manager, "en-US");
        manager.catalogue_translations.insert(
            "安全防护".to_string(),
            HashMap::from([("en-US".to_string(), "Server security".to_string())]),
        );
        assert_eq!(
            translate_catalogue_internal(&manager, "安全防护"),
            "Server security"
        );
        assert_eq!(
            translate_catalogue_internal(&manager, "常用工具"),
            "Common Tools"
        );
        assert_eq!(translate_catalogue_internal(&manager, "unknown"), "unknown");

        manager.current_language = "zh-CN".to_string();
        assert_eq!(
            translate_catalogue_internal(&manager, "安全防护"),
            "安全防护"
        );
    }

    #[test]
    fn catalogue_category_uses_embedded_japanese_translation_without_server_entry() {
        let mut manager = I18nManager::new();
        load_language_internal(&mut manager, "ja-JP");

        assert_eq!(
            translate_catalogue_internal(&manager, "安全防护"),
            "セキュリティ"
        );
    }

    #[test]
    fn embedded_release_catalogs_are_complete_and_preserve_placeholders() {
        let english = embedded_language("en-US").expect("embedded en-US must be valid JSON");

        for (code, _) in EMBEDDED_LANGUAGE_CATALOGS {
            let catalog = embedded_language(code)
                .unwrap_or_else(|| panic!("embedded {code} must be valid JSON"));
            assert_eq!(
                catalog.data.len(),
                english.data.len(),
                "{code} must contain the complete release key set"
            );
            for (key, english_value) in &english.data {
                let translated = catalog
                    .data
                    .get(key)
                    .unwrap_or_else(|| panic!("{code} is missing key {key}"));
                assert!(
                    !translated.trim().is_empty(),
                    "{code} has an empty key {key}"
                );
                assert_eq!(
                    placeholders(translated),
                    placeholders(english_value),
                    "{code} changed placeholders for key {key}"
                );
            }
        }

        let languages = scan_available_languages();
        for (code, _) in EMBEDDED_LANGUAGE_CATALOGS {
            assert!(
                languages
                    .iter()
                    .any(|language| language.code.eq_ignore_ascii_case(code)),
                "{code} must be listed without an external language directory"
            );
        }
    }

    #[test]
    fn external_catalog_overrides_embedded_and_keeps_missing_keys() {
        let mut external = LanguageFile {
            language: "Custom German".to_string(),
            author: "User".to_string(),
            data: HashMap::from([("系统安装".to_string(), "Eigene Installation".to_string())]),
        };
        merge_embedded_fallback("de-DE", &mut external);
        assert_eq!(
            external.data.get("系统安装").map(String::as_str),
            Some("Eigene Installation")
        );
        assert!(external.data.contains_key("系统备份"));
    }

    #[test]
    fn test_translate_with_args_sequential() {
        init("zh-CN");
        // zh-CN 下译文即原文，验证占位符按顺序被替换
        assert_eq!(
            translate_with_args("已选择 {} 个分区", &["3".to_string()]),
            "已选择 3 个分区"
        );
        assert_eq!(
            translate_with_args("{} -> {}", &["A".to_string(), "B".to_string()]),
            "A -> B"
        );
    }

    #[test]
    fn test_translate_with_args_arity_mismatch() {
        init("zh-CN");
        // 参数不足时，多余占位符原样保留
        assert_eq!(
            translate_with_args("{} / {}", &["仅一个".to_string()]),
            "仅一个 / {}"
        );
        // 参数过多时，多余参数被忽略
        assert_eq!(
            translate_with_args("只有 {}", &["A".to_string(), "B".to_string()]),
            "只有 A"
        );
    }

    #[test]
    fn test_tr_macro_with_args() {
        init("zh-CN");
        assert_eq!(tr!("欢迎使用 {}", "LetRecovery"), "欢迎使用 LetRecovery");
        let formatted_size = format!("{:.1}", 12.34_f64);
        assert_eq!(tr!("已用 {} GB", formatted_size), "已用 12.3 GB");
    }
}
