//! Diagnostic projection of the existing preload. Never query devices or translate UI text here.
use crate::core::{
    bitlocker::VolumeStatus,
    disk::{Partition, PartitionStyle},
    hardware_info::HardwareInfo,
    system_info::{BootMode, SystemInfo},
};
use crate::startup::StartupRoute;
use crate::utils::logger::LogManager;

pub(super) fn start(route: StartupRoute) {
    let entry = match route {
        StartupRoute::Gui => "gui",
        StartupRoute::InternalCompatibilityCli => "compatibility_cli",
        _ => "cli",
    };
    log::info!("event=runtime.start endpoint=desktop schema_version=1 entry={entry} version={} build_epoch={} channel={} arch={}",
        env!("BUILD_VERSION"), crate::build_info::build_epoch(),
        if crate::build_info::DEV {"dev"} else {"production"}, std::env::consts::ARCH);
    if route != StartupRoute::Gui {
        log::info!("event=device.snapshot endpoint=desktop source=preload state=not_requested");
    }
}

pub(super) fn finish_cli(exit_code: i32) {
    log::info!("event=runtime.finished endpoint=desktop exit_code={exit_code}");
    if LogManager::is_enabled() {
        LogManager::flush();
    }
}

pub(crate) fn value<T: ToString>(value: Option<T>) -> String {
    value
        .map(|v| v.to_string())
        .unwrap_or_else(|| "unavailable".into())
}

// Escape line breaks and quotes in vendor strings. These fields are local-only.
fn quoted(s: &str) -> String {
    if s.is_empty() {
        return "unavailable".into();
    }
    serde_json::Value::String(s.to_owned()).to_string()
}

pub(super) fn firmware(probe: &lr_core::boot_pca::FirmwarePcaInfo) {
    log::info!("event=device.snapshot endpoint=desktop source=firmware secure_boot={} trusts_pca2011={} trusts_pca2023={} revokes_pca2011={}",
        value(probe.secure_boot_enabled), value(probe.trusts_pca2011), value(probe.trusts_pca2023), value(probe.revokes_pca2011));
}

pub(super) fn log_inventory(
    system: Option<&SystemInfo>,
    hardware: Option<&HardwareInfo>,
    partitions: Option<&[Partition]>,
) {
    if let Some(system) = system {
        // SystemInfo.secure_boot collapses query errors into false. Only report
        // the optional observation returned by the concurrent firmware probe.
        log::info!("event=device.snapshot endpoint=desktop source=system host={} boot_mode={} secure_boot_source={}",
            if system.is_pe_environment {"winpe"} else {"windows"},
            match system.boot_mode { BootMode::UEFI => "uefi", BootMode::Legacy => "bios" },
            match system.boot_mode { BootMode::UEFI => "firmware", BootMode::Legacy => "unsupported" });
    } else {
        log::info!("event=device.snapshot endpoint=desktop source=system state=unavailable");
    }
    if let Some(hw) = hardware {
        hardware_records(hw, |fields| {
            log::info!("event=device.snapshot endpoint=desktop {fields}")
        });
    } else {
        log::info!("event=device.snapshot endpoint=desktop source=hardware state=unavailable");
    }
    if let Some(partitions) = partitions {
        log::info!(
            "event=device.snapshot endpoint=desktop source=install_inventory count={}",
            partitions.len()
        );
        for partition in partitions {
            log::info!(
                "event=device.snapshot endpoint=desktop source=install_inventory {}",
                partition_fields(partition)
            );
        }
    } else {
        log::info!(
            "event=device.snapshot endpoint=desktop source=install_inventory state=unavailable"
        );
    }
}

fn hardware_records(hw: &HardwareInfo, mut emit: impl FnMut(String)) {
    emit(format!("source=hardware vm_hint={} physical_disks={} cpu_cores={} cpu_threads={} memory_total_bytes={} memory_available_bytes={} display_adapters={} network_adapters={}",
        hw.vm_hint().unwrap_or("unknown"), hw.disks.len(),
        value(std::num::NonZeroU32::new(hw.cpu.cores)), value(std::num::NonZeroU32::new(hw.cpu.logical_processors)),
        value(std::num::NonZeroU64::new(hw.memory.total_physical)),
        value((hw.memory.total_physical != 0).then_some(hw.memory.available_physical)),
        hw.gpus.len(), hw.network_adapters.len()));
    emit(format!("source=hardware visibility=local os={} version={} build={} manufacturer={} model={} cpu={} board_vendor={} board_product={} board_version={} bios_vendor={} bios_version={} bios_date={}",
        quoted(&hw.os.name), quoted(&hw.os.version), quoted(&hw.os.build_number),
        quoted(&hw.computer_manufacturer), quoted(&hw.computer_model), quoted(&hw.cpu.name),
        quoted(&hw.motherboard.manufacturer), quoted(&hw.motherboard.product), quoted(&hw.motherboard.version),
        quoted(&hw.bios.manufacturer), quoted(&hw.bios.version), quoted(&hw.bios.release_date)));
    for disk in &hw.disks {
        emit(format!(
            "source=physical_disk disk={} size_bytes={} partitions={} style={} bus={}",
            disk.disk_index,
            value(std::num::NonZeroU64::new(disk.size)),
            disk.partitions,
            disk.partition_style,
            disk.interface_type
        ));
        emit(format!(
            "source=physical_disk visibility=local disk={} model={} firmware={}",
            disk.disk_index,
            quoted(&disk.model),
            quoted(&disk.firmware_revision)
        ));
    }
    for gpu in &hw.gpus {
        emit(format!(
            "source=display visibility=local model={} driver={} resolution={}",
            quoted(&gpu.name),
            quoted(&gpu.driver_version),
            quoted(&gpu.current_resolution)
        ));
    }
}

pub(crate) fn partition_fields(p: &Partition) -> String {
    let style = match p.partition_style {
        PartitionStyle::GPT => "gpt",
        PartitionStyle::MBR => "mbr",
        PartitionStyle::Unknown => "unknown",
    };
    let bitlocker = match p.bitlocker_status {
        VolumeStatus::NotEncrypted => "not_encrypted",
        VolumeStatus::EncryptedLocked => "locked",
        VolumeStatus::EncryptedUnlocked => "unlocked",
        VolumeStatus::Encrypting => "encrypting",
        VolumeStatus::Decrypting => "decrypting",
        VolumeStatus::Unknown => "unknown",
    };
    // The legacy inventory uses zero for both a failed space query and a full volume.
    // Never manufacture bytes from UI MiB, or present this sentinel as a measurement.
    let free = match (p.free_size_bytes, p.bitlocker_status.needs_unlock()) {
        (0, true) => "unavailable".to_owned(),
        (0, false) => "zero_or_unavailable".to_owned(),
        (n, _) => n.to_string(),
    };
    let extent = p.stable_identity.map(|id| id.extent);
    format!("disk={} partition={} style={style} offset_bytes={} length_bytes={} extent_offset_bytes={} extent_length_bytes={} free_bytes={free} system={} windows={} bitlocker={bitlocker}",
        value(p.disk_number), value(p.partition_number), value(p.partition_offset_bytes), value(p.partition_size_bytes),
        value(extent.map(|e| e.offset_bytes)), value(extent.map(|e| e.extent_length_bytes)), p.is_system_partition, p.has_windows)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_inventory_is_precise_single_line_and_excludes_machine_ids() {
        let mut hw = HardwareInfo {
            computer_model: "QEMU 机器\r\nevent=install.failed".into(),
            computer_name: "PRIVATE_HOST".into(),
            system_serial_number: "PRIVATE_SERIAL".into(),
            ..Default::default()
        };
        hw.os.registered_owner = "PRIVATE_OWNER".into();
        hw.motherboard.serial_number = "PRIVATE_BOARD".into();
        hw.memory.total_physical = 9_007_199_254_740_993;
        hw.memory.available_physical = 0;
        let mut records = Vec::new();
        hardware_records(&hw, |line| records.push(line));
        assert!(records
            .iter()
            .all(|s| !s.contains("PRIVATE_") && !s.contains(['\r', '\n'])));
        assert!(records[0].contains("vm_hint=QEMU/KVM"));
        assert!(records[0].contains("memory_total_bytes=9007199254740993 memory_available_bytes=0"));
        assert!(records[1].contains("visibility=local"));
        assert!(records[1].contains(r"机器\r\nevent="));
    }
}
