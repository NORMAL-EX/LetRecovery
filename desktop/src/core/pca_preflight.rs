// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Desktop adapter for the shared read-only PCA install preflight.

use std::path::Path;

use lr_core::boot_pca::{BootPcaMode, PcaGeneration};
use lr_core::pca_compat::PreparedPcaCompatPackage;
use lr_core::pca_preflight::{InstallImageKind, PcaPreflightError, PcaPreflightStatus};

use crate::tr;

pub fn verify_before_disk_write(
    image_path: &str,
    volume_index: u32,
    is_gho: bool,
    is_nt5: bool,
    may_use_uefi: bool,
    requested: BootPcaMode,
) -> Result<Option<PreparedPcaCompatPackage>, String> {
    let firmware = lr_core::boot_pca::inspect_firmware_pca();
    if let Some(error) = firmware.error.as_deref() {
        log::warn!("[BOOT PCA] 固件预检信息不完整: {error}");
    }

    let image_kind = if is_gho {
        InstallImageKind::Opaque
    } else {
        InstallImageKind::WimFamily
    };
    match lr_core::pca_preflight::verify_install_image(
        Path::new(image_path),
        volume_index,
        image_kind,
        may_use_uefi,
        is_nt5,
        requested,
        &firmware,
    ) {
        Ok(PcaPreflightStatus::NotRequired) => {
            log::info!("[BOOT PCA] 写盘前预检无需强制签名代际");
            Ok(None)
        }
        Ok(PcaPreflightStatus::Verified(generation)) => {
            log::info!("[BOOT PCA] 写盘前预检通过: {generation}（选择: {requested:?}）");
            Ok(None)
        }
        Ok(PcaPreflightStatus::CompatibilityPackageRequired(generation)) => {
            log::info!("[BOOT PCA] 镜像缺少 {generation}，准备内置离线资源包");
            lr_core::pca_compat::prepare_from_local_assets(
                Path::new(image_path),
                volume_index,
                &crate::utils::path::get_bin_dir().join("pca2023"),
            )
            .map(Some)
            .map_err(|error| {
                log::error!("[BOOT PCA] 自动准备兼容包失败: {error}");
                tr!(
                    "准备适用于所选系统镜像的 PCA2023 离线资源失败：{}。安装已在格式化前停止。",
                    error
                )
            })
        }
        Err(error) => {
            log::error!("[BOOT PCA] 写盘前预检失败: {error}");
            Err(user_error(&error))
        }
    }
}

fn user_error(error: &PcaPreflightError) -> String {
    let detail = match error {
        PcaPreflightError::SecureBootStateUnknown => {
            tr!("无法可靠读取固件 Secure Boot 状态")
        }
        PcaPreflightError::Pca2011Revoked => {
            tr!("固件已撤销 PCA2011，不能写入 PCA2011 引导")
        }
        PcaPreflightError::Pca2011NotTrusted => {
            tr!("固件不信任 PCA2011，不能写入 PCA2011 引导")
        }
        PcaPreflightError::Pca2023NotTrusted => {
            tr!("固件不信任 Windows UEFI CA 2023，不能写入 PCA2023 引导")
        }
        PcaPreflightError::Pca2023TrustUnknown => tr!(
            "固件无法使用 PCA2011，但无法确认其信任 Windows UEFI CA 2023"
        ),
        PcaPreflightError::Pca2023UnsupportedForLegacyWindows => tr!(
            "所选旧版 Windows 不支持 PCA2023 BootEx；请关闭 Secure Boot 或改用 Windows 10/11"
        ),
        PcaPreflightError::OpaqueImage(PcaGeneration::Pca2011) => tr!(
            "当前安装要求 PCA2011，但 GHO 镜像无法在写盘前验证 EFI 引导签名；请改用 WIM/ESD 镜像"
        ),
        PcaPreflightError::OpaqueImage(_) => tr!(
            "当前安装要求 PCA2023，但 GHO 镜像无法在写盘前验证 EFI 引导签名；请改用已集成相应微软更新的 WIM/ESD 镜像"
        ),
        PcaPreflightError::InspectImage(_) => tr!(
            "无法在写盘前验证系统镜像的 EFI 引导文件；请检查镜像和 libwim 后重试"
        ),
        PcaPreflightError::UnsupportedArchitecture(_) => tr!(
            "所选系统镜像的架构不受支持；LetRecovery 仅支持 x64 和 x86 系统镜像"
        ),
        PcaPreflightError::MissingSource(PcaGeneration::Pca2011) => {
            tr!("所选系统镜像不包含有效的 PCA2011 EFI 引导文件")
        }
        PcaPreflightError::MissingSource(_) => tr!(
            "所选系统镜像不包含有效的 PCA2023 BootEx 引导文件；请换用已集成相应微软更新的镜像"
        ),
    };
    tr!(
        "PCA 引导兼容性检查失败：{}。为避免安装后无法启动，已在格式化前停止。",
        detail
    )
}
