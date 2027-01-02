// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 界面文字的译文。和主程序用同一份语言文件（`assets/release/lang`），构建时只挑出安装程序用得到的
//! （见 `build.rs`），免得把几 MB 的语言文件全带上。
use std::collections::BTreeMap;

/// 语言代码 → (原文 → 译文)
type Table = BTreeMap<String, BTreeMap<String, String>>;

const STRINGS: &str = include_str!(concat!(env!("OUT_DIR"), "/strings.json"));

/// 使用这种语言。简体中文就是原文，繁体中文由简体转换
pub fn apply(code: &str) {
    let table: Table = serde_json::from_str(STRINGS).unwrap_or_default();
    let texts = table.get(code).cloned().unwrap_or_default();
    let traditional = code == "zh-TW";
    next_ui::i18n::set_language_code(code);
    next_ui::i18n::set_translator(move |text| {
        if traditional {
            return lr_core::traditional_chinese::to_traditional_chinese(text);
        }
        texts.get(text).cloned().unwrap_or_else(|| text.to_owned())
    });
    next_ui::i18n::sync_fluent(&[]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_text() {
        let table: Table = serde_json::from_str(STRINGS).unwrap();
        let count = table["en-US"].len();
        assert!(count > 30, "{count}");
        for code in ["en-US", "ja-JP", "ko-KR", "fr-FR", "de-DE"] {
            assert_eq!(table[code].len(), count, "{code}");
        }
    }
}
