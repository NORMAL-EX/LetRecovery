// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 自定义应答文件（unattend.xml；XP/2003 为 winnt.sif）从正常系统交给 PE 的约定。
//!
//! 应答文件里可以写安装后要执行的命令。放在公共数据分区上，重启前会被低权限程序换掉，所以它和
//! 管理员密码、BitLocker 恢复密码一样放进本次安装专用的启动镜像，长度与 SHA-256 由已认证的清单绑定。
//! 旧版 PE 不认识这份文件：只有镜像声明了 [`PE_CUSTOM_UNATTEND_CAPABILITY`] 才能使用。
use anyhow::{bail, Context, Result};

use crate::handoff_manifest::{ArtifactLocation, ArtifactRecord, ArtifactRole};

/// 启动镜像根目录下的文件名；安装配置里的 `CustomUnattendFile` 也写这个名字
pub const PROTECTED_CUSTOM_UNATTEND_FILE_NAME: &str = "LR_CustomUnattend.xml";
pub const PROTECTED_CUSTOM_UNATTEND_WIM_PATH: &str = "\\LR_CustomUnattend.xml";
/// 应答文件的大小上限（实际的应答文件一般只有几十 KB）
pub const PROTECTED_CUSTOM_UNATTEND_MAX_BYTES: u64 = 4 * 1024 * 1024;
/// PE 镜像在 `handoff-capabilities.txt` 里声明的能力
pub const PE_CUSTOM_UNATTEND_CAPABILITY: &str = "custom-unattend-v1";

fn check_length(bytes: &[u8]) -> Result<()> {
    if bytes.is_empty() {
        bail!("custom unattend file is empty");
    }
    if bytes.len() as u64 > PROTECTED_CUSTOM_UNATTEND_MAX_BYTES {
        bail!(
            "custom unattend file has {} bytes, the limit is {}",
            bytes.len(),
            PROTECTED_CUSTOM_UNATTEND_MAX_BYTES
        );
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> Result<[u8; 32]> {
    crate::install_handoff::decode_hex_array::<32>(
        &crate::hash::sha256_bytes(bytes),
        "protected custom unattend SHA-256",
    )
}

/// 清单里登记的一条：内容来自 `bytes`，位置在私有启动镜像
pub fn artifact_record(bytes: &[u8]) -> Result<ArtifactRecord> {
    check_length(bytes)?;
    Ok(ArtifactRecord {
        role: ArtifactRole::CustomUnattend,
        location: ArtifactLocation::ProtectedBoot,
        ordinal: 0,
        relative_path: PROTECTED_CUSTOM_UNATTEND_FILE_NAME.to_owned(),
        length_bytes: bytes.len() as u64,
        sha256: digest(bytes)?,
    })
}

/// 核对 `bytes` 与清单里的那一条一致（两端共用）
pub fn verify_record(record: &ArtifactRecord, bytes: &[u8]) -> Result<()> {
    let expected = artifact_record(bytes).context("describe protected custom unattend")?;
    if *record != expected {
        bail!("protected custom unattend does not match its manifest binding");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_binds_exact_bytes_in_the_protected_boot_payload() {
        let record = artifact_record(b"<unattend/>").unwrap();
        assert_eq!(record.role, ArtifactRole::CustomUnattend);
        assert_eq!(record.location, ArtifactLocation::ProtectedBoot);
        assert_eq!(record.relative_path, PROTECTED_CUSTOM_UNATTEND_FILE_NAME);
        assert_eq!(record.length_bytes, 11);
        verify_record(&record, b"<unattend/>").unwrap();
        assert!(verify_record(&record, b"<unattend />").is_err());
        let mut moved = record.clone();
        moved.location = ArtifactLocation::PublicData;
        assert!(verify_record(&moved, b"<unattend/>").is_err());
    }

    #[test]
    fn empty_and_oversized_files_are_rejected() {
        assert!(artifact_record(b"").is_err());
        let large = vec![b' '; PROTECTED_CUSTOM_UNATTEND_MAX_BYTES as usize + 1];
        assert!(artifact_record(&large).is_err());
    }
}
