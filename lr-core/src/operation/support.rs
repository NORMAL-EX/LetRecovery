use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::OnceLock;

use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};

use super::checkpoint::{write_atomic, OperationCheckpoint};
use super::{OperationError, OperationErrorKind, OperationKind, OperationStatus, StepStatus};

const DEFAULT_ATTACHMENT_LIMIT: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportOperationStep {
    pub id: String,
    pub name: String,
    pub status: StepStatus,
    pub attempts: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<OperationErrorKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportOperationSummary {
    pub operation_id: String,
    pub kind: OperationKind,
    pub status: OperationStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_step: Option<String>,
    pub revision: u64,
    pub created_unix_ms: u64,
    pub updated_unix_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partition_number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_size_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partition_size_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<OperationErrorKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub steps: Vec<SupportOperationStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportAttachment {
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    pub truncated: bool,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportBundle {
    pub schema_version: u32,
    pub generated_unix_ms: u64,
    pub application: String,
    pub application_version: String,
    pub endpoint: String,
    pub environment: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<SupportOperationSummary>,
    pub attachments: Vec<SupportAttachment>,
}

impl SupportBundle {
    pub fn write_json(&self, path: &Path) -> Result<(), OperationError> {
        let data = serde_json::to_vec_pretty(self).map_err(|error| {
            OperationError::new(
                OperationErrorKind::State,
                None::<String>,
                format!("serialize support bundle: {error}"),
                false,
            )
        })?;
        write_atomic(path, &data)
            .map_err(|error| OperationError::io("write support bundle", &error))
    }
}

pub struct SupportBundleBuilder {
    bundle: SupportBundle,
    explicit_secrets: Vec<String>,
    attachment_limit: usize,
}

impl SupportBundleBuilder {
    pub fn new(
        application: impl Into<String>,
        application_version: impl Into<String>,
        endpoint: impl Into<String>,
        generated_unix_ms: u64,
    ) -> Result<Self, OperationError> {
        let application = application.into();
        let application_version = application_version.into();
        let endpoint = endpoint.into();
        validate_label(&application, "application")?;
        validate_label(&application_version, "application version")?;
        validate_label(&endpoint, "endpoint")?;
        Ok(Self {
            bundle: SupportBundle {
                schema_version: 1,
                generated_unix_ms,
                application,
                application_version,
                endpoint,
                environment: BTreeMap::new(),
                operation: None,
                attachments: Vec::new(),
            },
            explicit_secrets: Vec::new(),
            attachment_limit: DEFAULT_ATTACHMENT_LIMIT,
        })
    }

    pub fn attachment_limit(mut self, limit: usize) -> Result<Self, OperationError> {
        if limit == 0 || limit > 4 * 1024 * 1024 {
            return Err(OperationError::validation(
                "support attachment limit must be between 1 byte and 4 MiB",
            ));
        }
        self.attachment_limit = limit;
        Ok(self)
    }

    pub fn redact_value(&mut self, value: impl Into<String>) {
        let value = value.into();
        if value.len() >= 4 && !self.explicit_secrets.contains(&value) {
            self.explicit_secrets.push(value);
            self.explicit_secrets
                .sort_by_key(|secret| std::cmp::Reverse(secret.len()));
        }
    }

    pub fn add_environment(
        &mut self,
        key: impl Into<String>,
        value: impl AsRef<str>,
    ) -> Result<(), OperationError> {
        let key = key.into();
        validate_key(&key)?;
        let value = self.redact(value.as_ref());
        self.bundle.environment.insert(key, value);
        Ok(())
    }

    pub fn set_operation(&mut self, checkpoint: &OperationCheckpoint) {
        let target = checkpoint.target.as_ref();
        self.bundle.operation = Some(SupportOperationSummary {
            operation_id: checkpoint.operation_id.clone(),
            kind: checkpoint.kind,
            status: checkpoint.status,
            current_step: checkpoint.current_step.clone(),
            revision: checkpoint.revision,
            created_unix_ms: checkpoint.created_unix_ms,
            updated_unix_ms: checkpoint.updated_unix_ms,
            disk_number: target.and_then(|value| value.disk_number),
            partition_number: target.and_then(|value| value.partition_number),
            disk_size_bytes: target.and_then(|value| value.disk_size_bytes),
            partition_size_bytes: target.and_then(|value| value.partition_size_bytes),
            error_kind: checkpoint.last_error.as_ref().map(|error| error.kind),
            error_message: checkpoint
                .last_error
                .as_ref()
                .map(|error| self.redact(&error.message)),
            steps: checkpoint
                .steps
                .iter()
                .map(|step| SupportOperationStep {
                    id: step.id.clone(),
                    name: step.name.clone(),
                    status: step.status,
                    attempts: step.attempts,
                    error_kind: step.last_error.as_ref().map(|error| error.kind),
                    error_message: step
                        .last_error
                        .as_ref()
                        .map(|error| self.redact(&error.message)),
                })
                .collect(),
        });
    }

    pub fn add_text(
        &mut self,
        label: impl Into<String>,
        source_name: Option<String>,
        content: &str,
    ) -> Result<(), OperationError> {
        let label = label.into();
        validate_label(&label, "attachment label")?;
        let (content, truncated) = tail_text(content.as_bytes(), self.attachment_limit);
        self.add_attachment(
            label,
            source_name.map(|name| safe_source_name(Path::new(&name))),
            self.redact(&content),
            truncated,
        )
    }

    pub fn add_text_file(
        &mut self,
        label: impl Into<String>,
        path: &Path,
    ) -> Result<(), OperationError> {
        let metadata = fs::metadata(path)
            .map_err(|error| OperationError::io("read support attachment metadata", &error))?;
        if !metadata.is_file() {
            return Err(OperationError::validation(
                "support attachment is not a regular file",
            ));
        }
        let bytes = read_tail(path, self.attachment_limit)
            .map_err(|error| OperationError::io("read support attachment", &error))?;
        let content = diagnostic_text(&bytes.data);
        self.add_attachment(
            label.into(),
            Some(safe_source_name(path)),
            self.redact(&content),
            bytes.truncated || std::str::from_utf8(&bytes.data).is_err(),
        )
    }

    pub fn build(self) -> SupportBundle {
        self.bundle
    }

    fn add_attachment(
        &mut self,
        label: String,
        source_name: Option<String>,
        content: String,
        truncated: bool,
    ) -> Result<(), OperationError> {
        validate_label(&label, "attachment label")?;
        // Replacement tokens can enlarge a record. Apply the limit to the final bytes.
        let (mut content, reduced) = tail_text(content.as_bytes(), self.attachment_limit);
        if content.len() > self.attachment_limit {
            content.clear();
        }
        self.bundle.attachments.push(SupportAttachment {
            label,
            source_name: source_name.map(|name| self.redact(&name)),
            truncated: truncated || reduced,
            content,
        });
        Ok(())
    }

    fn redact(&self, input: &str) -> String {
        let mut output = input.to_string();
        for secret in &self.explicit_secrets {
            output = output.replace(secret, "[REDACTED]");
        }
        redact_log_text(&output)
    }
}

/// Legacy files are untrusted. Keep every valid line byte-for-byte (including
/// BOM, terminators, and unterminated tails). An undecodable record could hide
/// a credential, so a shared view records the gap instead of escaping its bytes.
/// No conversion here mutates the original file.
pub(crate) fn diagnostic_text(input: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(input) {
        return text.to_owned();
    }
    use std::fmt::Write as _;
    let mut out = String::with_capacity(input.len());
    let mut offset = 0;
    for line in input.split_inclusive(|b| *b == b'\n') {
        match std::str::from_utf8(line) {
            Ok(text) => out.push_str(text),
            Err(error) => {
                let bad = offset + error.valid_up_to();
                let _ = write!(
                    out,
                    "[RESTRICTED invalid_utf8 offset={bad} record_bytes={}]",
                    line.len()
                );
                if line.ends_with(b"\r\n") {
                    out.push_str("\r\n");
                } else if line.ends_with(b"\n") {
                    out.push('\n');
                }
            }
        }
        offset += line.len();
    }
    out
}

/// Remove entire PEM blocks before selecting lines. A bounded tail can start
/// mid-block: an unmatched END restricts the prefix rather than leaking it.
/// Ordinary logs use the borrowed fast path.
pub(crate) fn restrict_private_blocks(input: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    static DELIMITER: OnceLock<Regex> = OnceLock::new();
    let delimiter = DELIMITER.get_or_init(|| {
        Regex::new(r"(?i)-----(BEGIN|END) [^\r\n-]*PRIVATE KEY-----")
            .expect("static PEM delimiters")
    });
    let mut start = None;
    let mut copied = 0;
    let mut out = String::new();
    for capture in delimiter.captures_iter(input) {
        let marker = capture.get(0).unwrap();
        if capture[1].eq_ignore_ascii_case("begin") {
            start.get_or_insert(marker.start());
        } else {
            out.push_str(&input[copied..start.take().unwrap_or(copied)]);
            out.push_str("[REDACTED]");
            copied = marker.end();
        }
    }
    if let Some(begin) = start {
        out.push_str(&input[copied..begin]);
        out.push_str("[REDACTED]");
    } else if copied > 0 {
        out.push_str(&input[copied..]);
    } else {
        return Cow::Borrowed(input);
    }
    Cow::Owned(out)
}

/// Common projection for legacy text in handoff logs, support and feedback.
/// New events must omit credentials and device identifiers before formatting.
pub fn redact_log_text(input: &str) -> String {
    fn pattern(cell: &'static OnceLock<Regex>, source: &str) -> &'static Regex {
        cell.get_or_init(|| Regex::new(source).expect("static redaction expression"))
    }
    static PROFILE: OnceLock<Regex> = OnceLock::new();
    static EMAIL: OnceLock<Regex> = OnceLock::new();
    static BEARER: OnceLock<Regex> = OnceLock::new();
    static USERINFO: OnceLock<Regex> = OnceLock::new();
    static DEVICE: OnceLock<Regex> = OnceLock::new();
    static BARRIER: OnceLock<Regex> = OnceLock::new();
    let text = restrict_private_blocks(input);
    let text = signed_url_query_regex()
        .replace_all(&text, |m: &Captures<'_>| format!("{}[REDACTED]", &m[1]));
    let text =
        pattern(&USERINFO, r#"(?i)(https?://)[^/\s<>"@]+@"#).replace_all(&text, "${1}[REDACTED]@");
    let text =
        pattern(&BEARER, r#"(?i)\bbearer[ \t]+[^\s,;"']+"#).replace_all(&text, "Bearer [REDACTED]");
    let text =
        credential_regex().replace_all(&text, |m: &Captures<'_>| format!("{}[REDACTED]", &m[1]));
    let text = pattern(
        &PROFILE,
        r#"(?i)(?:\\\\\?\\)?[a-z]:[\\/]+(?:users|documents and settings)[\\/]+[^\\/\r\n"'<>|]+"#,
    )
    .replace_all(&text, "%USERPROFILE%");
    let text = pattern(&EMAIL, r"(?i)[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}")
        .replace_all(&text, "[EMAIL-REDACTED]");
    let text=pattern(&DEVICE,r"(?i)\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\b|\b(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}\b").replace_all(&text,"[ID-REDACTED]");
    let text = pattern(&BARRIER, r"LR_LOG_BARRIER_[0-9]+_[0-9a-f]+_[0-9]+")
        .replace_all(&text, "[LOG-BARRIER]");
    recovery_key_regex()
        .replace_all(&text, "[BITLOCKER-RECOVERY-KEY-REDACTED]")
        .into_owned()
}

fn signed_url_query_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(
            r#"(?i)([?&](?:sig|signature|auth|token|access_token|auth[_-]?key|wssecret|ossaccesskeyid|x-amz-signature|x-amz-credential|x-amz-security-token|x-goog-signature|x-goog-credential|code)=)[^&#\s]+"#,
        )
        .expect("signed URL query redaction regex is valid")
    })
}

struct TailBytes {
    data: Vec<u8>,
    truncated: bool,
}

fn read_tail(path: &Path, limit: usize) -> io::Result<TailBytes> {
    use std::io::{Read, Seek, SeekFrom};

    let mut file = fs::File::open(path)?;
    let length = file.metadata()?.len();
    let truncated = length > limit as u64;
    let read_limit = limit.saturating_add(8 * 1024);
    if length > read_limit as u64 {
        file.seek(SeekFrom::End(-(read_limit as i64)))?;
    }
    let mut data = Vec::with_capacity(length.min(read_limit as u64) as usize);
    file.take(read_limit as u64).read_to_end(&mut data)?;
    if truncated {
        data = complete_line_tail(&data, limit);
    }
    Ok(TailBytes { data, truncated })
}

fn tail_text(bytes: &[u8], limit: usize) -> (String, bool) {
    if bytes.len() <= limit {
        return (diagnostic_text(bytes), false);
    }
    let tail = complete_line_tail(bytes, limit);
    (diagnostic_text(&tail), true)
}

fn complete_line_tail(bytes: &[u8], limit: usize) -> Vec<u8> {
    let start = bytes.len().saturating_sub(limit);
    if start == 0 {
        return bytes.to_vec();
    }
    if bytes[start - 1] == b'\n' {
        return bytes[start..].to_vec();
    }
    let Some(relative_newline) = bytes[start..].iter().position(|byte| *byte == b'\n') else {
        return b"[TRUNCATED OVERLONG LINE OMITTED]".to_vec();
    };
    bytes[start + relative_newline + 1..].to_vec()
}

fn safe_source_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("attachment.txt")
        .to_string()
}

fn validate_key(value: &str) -> Result<(), OperationError> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(OperationError::validation(
            "support environment key is empty or contains unsupported characters",
        ));
    }
    Ok(())
}

fn validate_label(value: &str, field: &str) -> Result<(), OperationError> {
    if value.trim().is_empty() || value.len() > 256 || value.contains(['\r', '\n', '\0']) {
        return Err(OperationError::validation(format!(
            "{field} is empty, too long, or contains a control character"
        )));
    }
    Ok(())
}

fn credential_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(
            r#"(?i)((?:authorization|password|passwd|pwd|token|secret|api[_-]?key|recovery[_-]?(?:key|password)|session[_-]?id|serial(?:[_-]?number)?|computer[_-]?name|machine[_-]?name|device[_-]?id|用户名|密码|计算机名|设备编号|序列号)["']?[ \t]*[:=：][ \t]*(?:(?:bearer|basic)[ \t]+)?)(?:"(?:\\.|[^"\r\n\\])*"?|'[^'\r\n]*'?|[^\s,;&]+)"#,
        )
        .expect("credential redaction regex is valid")
    })
}

fn recovery_key_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"\b(?:[0-9]{6}[- ]?){7}[0-9]{6}\b")
            .expect("recovery-key redaction regex is valid")
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::operation::{OperationKind, StepDefinition};

    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

    fn temp_directory() -> PathBuf {
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("lr-support-bundle-{}-{id}", std::process::id()))
    }

    #[test]
    fn redacts_credentials_recovery_keys_and_explicit_values() {
        let mut builder = SupportBundleBuilder::new("LetRecovery", "1", "PE", 10).unwrap();
        builder.redact_value("private-user-value");
        builder
            .add_text(
                "log",
                None,
                "password=hunter2 token: abc Authorization=Bearer xyz\n\
                 111111-222222-333333-444444-555555-666666-777777-888888\n\
                 private-user-value",
            )
            .unwrap();
        let content = &builder.build().attachments[0].content;
        assert!(!content.contains("hunter2"));
        assert!(!content.contains("abc"));
        assert!(!content.contains("xyz"));
        assert!(!content.contains("111111-222222"));
        assert!(!content.contains("private-user-value"));
        assert!(content.contains("[REDACTED]"));
    }

    #[test]
    fn redacts_signed_url_query_credentials_without_hiding_safe_parameters() {
        let input = "https://cdn.example/image.wim?arch=x64&sig=secret-signature&X-Amz-Credential=credential-value&code=oauth-code&lang=zh-cn";
        let output = redact_log_text(input);
        assert!(output.contains("arch=x64"));
        assert!(output.contains("lang=zh-cn"));
        assert!(!output.contains("secret-signature"));
        assert!(!output.contains("credential-value"));
        assert!(!output.contains("oauth-code"));
        assert_eq!(output.matches("[REDACTED]").count(), 3);
    }

    #[test]
    fn file_attachment_keeps_only_name_and_truncated_tail() {
        let directory = temp_directory();
        fs::create_dir(&directory).unwrap();
        let path = directory.join("LetRecovery PE.log");
        fs::write(&path, "prefix-should-be-cut-secret=gone-TAIL").unwrap();

        let mut builder = SupportBundleBuilder::new("LetRecovery", "1", "PE", 10)
            .unwrap()
            .attachment_limit(12)
            .unwrap();
        builder.add_text_file("runtime log", &path).unwrap();
        let attachment = &builder.build().attachments[0];
        assert_eq!(
            attachment.source_name.as_deref(),
            Some("LetRecovery PE.log")
        );
        assert!(attachment.truncated);
        assert!(
            attachment.content.is_empty(),
            "the marker cannot fit within 12 bytes"
        );
        assert!(!attachment.content.contains("gone"));
        assert!(!attachment
            .content
            .contains(&directory.to_string_lossy().to_string()));

        fs::remove_file(path).unwrap();
        fs::remove_dir(directory).unwrap();
    }

    #[test]
    fn writes_self_contained_json_with_sanitized_operation_summary() {
        let directory = temp_directory();
        let destination = directory.join("support.json");
        let mut checkpoint = OperationCheckpoint::new(
            "pe-install",
            OperationKind::Install,
            [StepDefinition::new("verify", "Verify", true)],
            1,
        )
        .unwrap();
        checkpoint.begin_step("verify", 2).unwrap();
        checkpoint
            .fail_step(
                "verify",
                OperationError::verification("password=do-not-export"),
                3,
            )
            .unwrap();

        let mut builder = SupportBundleBuilder::new("LetRecovery", "1", "PE", 4).unwrap();
        builder.set_operation(&checkpoint);
        let bundle = builder.build();
        bundle.write_json(&destination).unwrap();

        let parsed: SupportBundle =
            serde_json::from_slice(&fs::read(&destination).unwrap()).unwrap();
        assert_eq!(parsed.operation.unwrap().status, OperationStatus::Failed);
        assert!(!fs::read_to_string(&destination)
            .unwrap()
            .contains("do-not-export"));

        fs::remove_file(destination).unwrap();
        fs::remove_dir(directory).unwrap();
    }

    #[test]
    fn untrusted_malformed_bytes_are_restricted_without_damaging_adjacent_text() {
        let safe = "\u{feff}保存 9007199254740993\r\n";
        let input = [
            safe.as_bytes(),
            b"password=unsafe\xffsuffix\r\n",
            b"last \t",
        ]
        .concat();
        let shared = diagnostic_text(&input);
        assert!(shared.starts_with(safe) && shared.ends_with("\r\nlast \t"));
        assert!(shared.contains("invalid_utf8 offset="));
        assert!(!shared.contains("unsafe") && !shared.contains('\u{fffd}'));
        let pem = redact_log_text(
            "-----BEGIN PRIVATE KEY-----\nprivate material\n-----END PRIVATE KEY-----\r\nnext",
        );
        assert!(!pem.contains("private material") && pem.ends_with("\r\nnext"));
    }
}
