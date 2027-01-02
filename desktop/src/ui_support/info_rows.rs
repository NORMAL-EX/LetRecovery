// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/pages/info.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

//! Native hardware-information and about pages.
//!
//! Hardware values are presented as a responsive category/item/value report ListView;
//! the page also retains a complete tab-separated representation for copying. The about page
//! exposes the existing persisted language, logging, easy-mode, download-connection,
//! image-engine and automatic update-check preferences. Link and settings controls emit
//! intents; this module never starts a browser or opens filesystem locations.

use std::cell::{Cell, RefCell};
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{
    RedrawWindow, HFONT, RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RDW_UPDATENOW,
};
use windows::Win32::UI::Controls::{
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT, LVITEMW, LVM_DELETEALLITEMS, LVM_INSERTCOLUMNW,
    LVM_INSERTITEMW, LVM_SETBKCOLOR, LVM_SETCOLUMNW, LVM_SETCOLUMNWIDTH,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETTEXTBKCOLOR, LVM_SETTEXTCOLOR, LVS_EX_DOUBLEBUFFER,
    LVS_EX_FULLROWSELECT, LVS_EX_INFOTIP, LVS_REPORT, LVS_SHOWSELALWAYS,
};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    IsWindowVisible, SendMessageW, SetWindowTextW, ShowWindow, BS_AUTOCHECKBOX, BS_OWNERDRAW,
    CBS_DROPDOWNLIST, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL, SW_HIDE, SW_SHOW,
    WM_SETFONT, WS_BORDER, WS_TABSTOP,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HardwareInfoRow {
    pub category: String,
    pub item: String,
    pub value: String,
}

impl HardwareInfoRow {
    fn new(category: impl Into<String>, item: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            category: category.into(),
            item: item.into(),
            value: value.into(),
        }
    }
}

pub fn hardware_info_rows(
    info: &crate::core::hardware_info::HardwareInfo,
    system: Option<&crate::core::system_info::SystemInfo>,
) -> Vec<HardwareInfoRow> {
    let mut rows = Vec::new();
    let mut previous_category = String::new();
    let mut push = |category: &str, item: &str, value: String| {
        // A report-style ListView has no native group header in this layout. Repeating the
        // category on every row makes the first two columns read like "System System ...".
        // Keep the category only on the first row of each contiguous section so the item and
        // value columns remain easy to scan without changing their order or content.
        let displayed_category = if previous_category == category {
            String::new()
        } else {
            previous_category.clear();
            previous_category.push_str(category);
            category.to_owned()
        };
        rows.push(HardwareInfoRow::new(
            displayed_category,
            item,
            display_value(value),
        ))
    };

    let system_category = crate::tr!("系统");
    push(
        &system_category,
        &crate::tr!("操作系统"),
        info.os.name.clone(),
    );
    push(
        &system_category,
        &crate::tr!("版本"),
        info.os.version.clone(),
    );
    push(
        &system_category,
        &crate::tr!("版本号"),
        info.os.build_number.clone(),
    );
    push(
        &system_category,
        &crate::tr!("系统架构"),
        localized_architecture(&info.os.architecture),
    );
    push(
        &system_category,
        &crate::tr!("计算机名"),
        info.computer_name.clone(),
    );
    if let Some(system) = system {
        push(
            &system_category,
            &crate::tr!("启动模式"),
            system.boot_mode.to_string(),
        );
        push(
            &system_category,
            "TPM",
            if system.tpm_enabled {
                crate::tr!("已开启 v{}", system.tpm_version)
            } else {
                crate::tr!("未开启")
            },
        );
        push(
            &system_category,
            &crate::tr!("安全启动"),
            yes_no(system.secure_boot),
        );
    }
    push(
        &system_category,
        "BitLocker",
        bitlocker_status_text(&info.system_bitlocker_status),
    );

    let device = crate::tr!("设备");
    push(
        &device,
        &crate::tr!("制造商"),
        crate::core::hardware_info::beautify_manufacturer_name(&info.computer_manufacturer),
    );
    push(&device, &crate::tr!("型号"), info.computer_model.clone());
    push(
        &device,
        &crate::tr!("设备编号"),
        info.system_serial_number.clone(),
    );
    push(
        &device,
        &crate::tr!("设备类型"),
        info.device_type.to_string(),
    );

    let cpu = crate::tr!("处理器");
    push(&cpu, &crate::tr!("型号"), info.cpu.name.clone());
    push(&cpu, &crate::tr!("制造商"), info.cpu.manufacturer.clone());
    push(&cpu, &crate::tr!("架构"), info.cpu.architecture.clone());
    push(&cpu, &crate::tr!("核心数"), info.cpu.cores.to_string());
    push(
        &cpu,
        &crate::tr!("逻辑处理器"),
        info.cpu.logical_processors.to_string(),
    );
    push(
        &cpu,
        &crate::tr!("最大频率"),
        format!("{} MHz", info.cpu.max_clock_speed),
    );
    push(&cpu, &crate::tr!("AI 支持"), yes_no(info.cpu.supports_ai));

    let memory = crate::tr!("内存");
    push(
        &memory,
        &crate::tr!("总容量"),
        format_gib(info.memory.total_physical),
    );
    push(
        &memory,
        &crate::tr!("可用容量"),
        format_gib(info.memory.available_physical),
    );
    push(
        &memory,
        &crate::tr!("使用率"),
        format!("{}%", info.memory.memory_load),
    );
    push(
        &memory,
        &crate::tr!("插槽数"),
        info.memory.slot_count.to_string(),
    );
    for (index, stick) in info.memory.sticks.iter().enumerate() {
        push(
            &memory,
            &crate::tr!("内存条 {}", index + 1),
            format!(
                "{} | {} | {} | {} MHz | {}",
                crate::core::hardware_info::beautify_memory_manufacturer(&stick.manufacturer),
                display_value(stick.part_number.clone()),
                format_gib(stick.capacity),
                stick.speed,
                display_value(stick.device_locator.clone())
            ),
        );
    }

    let board = crate::tr!("主板与 BIOS");
    push(
        &board,
        &crate::tr!("主板制造商"),
        info.motherboard.manufacturer.clone(),
    );
    push(
        &board,
        &crate::tr!("主板型号"),
        info.motherboard.product.clone(),
    );
    push(
        &board,
        &crate::tr!("主板序列号"),
        info.motherboard.serial_number.clone(),
    );
    push(&board, &crate::tr!("BIOS 版本"), info.bios.version.clone());
    push(
        &board,
        &crate::tr!("BIOS 日期"),
        info.bios.release_date.clone(),
    );

    let graphics = crate::tr!("显卡");
    for (index, gpu) in info.gpus.iter().enumerate() {
        let prefix = crate::tr!("显卡 {}", index + 1);
        push(
            &graphics,
            &prefix,
            crate::core::hardware_info::beautify_gpu_name(&gpu.name),
        );
        push(
            &graphics,
            &crate::tr!("{} 驱动", prefix),
            format!("{} ({})", gpu.driver_version, gpu.driver_date),
        );
        push(
            &graphics,
            &crate::tr!("{} 显存", prefix),
            format_gib(gpu.video_memory),
        );
        push(
            &graphics,
            &crate::tr!("{} 显示模式", prefix),
            format!("{} @ {} Hz", gpu.current_resolution, gpu.refresh_rate),
        );
    }

    let storage = crate::tr!("存储");
    for disk in &info.disks {
        let prefix = crate::tr!("磁盘 {}", disk.disk_index);
        push(&storage, &prefix, disk.model.clone());
        push(
            &storage,
            &crate::tr!("{} 容量", prefix),
            format_gib(disk.size),
        );
        push(
            &storage,
            &crate::tr!("{} 接口与分区表", prefix),
            format!("{} | {}", disk.interface_type, disk.partition_style),
        );
        push(
            &storage,
            &crate::tr!("{} 类型", prefix),
            if disk.is_ssd {
                crate::tr!("固态硬盘")
            } else {
                display_value(disk.media_type.clone())
            },
        );
        push(
            &storage,
            &crate::tr!("{} 序列号", prefix),
            disk.serial_number.clone(),
        );
    }

    let network = crate::tr!("网络");
    for (index, adapter) in info.network_adapters.iter().enumerate() {
        let prefix = crate::tr!("网卡 {}", index + 1);
        push(&network, &prefix, adapter.description.clone());
        push(
            &network,
            &crate::tr!("{} MAC", prefix),
            adapter.mac_address.clone(),
        );
        push(
            &network,
            &crate::tr!("{} IP", prefix),
            adapter.ip_addresses.join(", "),
        );
        push(
            &network,
            &crate::tr!("{} 状态", prefix),
            network_link_status_text(&localized_network_status(&adapter.status), adapter.speed),
        );
    }

    if let Some(battery) = &info.battery {
        let category = crate::tr!("电池");
        push(
            &category,
            &crate::tr!("当前电量"),
            format!("{}%", battery.charge_percent),
        );
        push(
            &category,
            &crate::tr!("充电状态"),
            if battery.is_charging {
                crate::tr!("充电中")
            } else if battery.is_ac_connected {
                crate::tr!("已连接电源")
            } else {
                crate::tr!("放电中")
            },
        );
        push(&category, &crate::tr!("型号"), battery.model.clone());
        push(
            &category,
            &crate::tr!("设计容量"),
            format!("{} mWh", battery.design_capacity_mwh),
        );
        push(
            &category,
            &crate::tr!("最大容量"),
            format!("{} mWh", battery.full_charge_capacity_mwh),
        );
    }

    rows
}

fn network_link_status_text(status: &str, speed_bps: u64) -> String {
    if speed_bps == 0 {
        format!("{} | {}", status, crate::tr!("未知"))
    } else {
        format!("{} | {} Mbps", status, speed_bps / 1_000_000)
    }
}

fn display_value(value: String) -> String {
    if value.trim().is_empty() {
        crate::tr!("未知")
    } else {
        value
    }
}

fn localized_architecture(value: &str) -> String {
    match value.trim() {
        "32 位" | "32-bit" => crate::tr!("32 位"),
        "64 位" | "64-bit" => crate::tr!("64 位"),
        _ => display_value(value.to_owned()),
    }
}

fn localized_network_status(value: &str) -> String {
    match value.trim() {
        // The fallback adapter collector translated this value when the startup snapshot was
        // created. Normalize both language variants so a later language switch is complete.
        "已连接" | "Connected" => crate::tr!("已连接"),
        _ => display_value(value.to_owned()),
    }
}

fn yes_no(value: bool) -> String {
    if value {
        crate::tr!("是")
    } else {
        crate::tr!("否")
    }
}

fn format_gib(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    if (bytes as f64) < 1024.0 * MIB {
        format!("{:.0} MiB", bytes as f64 / MIB)
    } else {
        format!("{:.1} GiB", bytes as f64 / 1024.0 / MIB)
    }
}

fn bitlocker_status_text(status: &crate::core::hardware_info::BitLockerStatus) -> String {
    use crate::core::hardware_info::BitLockerStatus;
    match status {
        BitLockerStatus::Encrypted => crate::tr!("已加密"),
        BitLockerStatus::NotEncrypted => crate::tr!("未加密"),
        BitLockerStatus::EncryptionInProgress => crate::tr!("加密中"),
        BitLockerStatus::DecryptionInProgress => crate::tr!("解密中"),
        BitLockerStatus::Unknown => crate::tr!("未知"),
    }
}

// ---- 以下测试从旧界面移过来（只保留仍然适用的） ----
#[cfg(test)]
mod tests {
    // @item use super::*;
    use super::*;

    // @item unknown_link_speed_is_never_rendered_as_zero_mbps
    #[test]
    fn unknown_link_speed_is_never_rendered_as_zero_mbps() {
        let unknown = network_link_status_text("已连接", 0);
        assert!(unknown.contains(&crate::tr!("未知")));
        assert!(!unknown.contains("0 Mbps"));
        assert_eq!(
            network_link_status_text("已连接", 1_000_000_000),
            "已连接 | 1000 Mbps"
        );
    }

    // @item hardware_structure_maps_to_category_item_value_rows
    #[test]
    fn hardware_structure_maps_to_category_item_value_rows() {
        let info = crate::core::hardware_info::HardwareInfo {
            computer_name: "TEST-PC".into(),
            cpu: crate::core::hardware_info::CpuInfo {
                name: "Example CPU".into(),
                ..Default::default()
            },
            memory: crate::core::hardware_info::MemoryInfo {
                total_physical: 16 * 1024 * 1024 * 1024,
                ..Default::default()
            },
            gpus: vec![crate::core::hardware_info::GpuInfo {
                name: "Example GPU".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let rows = hardware_info_rows(&info, None);
        assert!(rows.iter().any(|row| row.value == "TEST-PC"));
        assert!(rows.iter().any(|row| row.value == "Example CPU"));
        assert!(rows.iter().any(|row| row.value.contains("16.0 GiB")));
        assert!(rows.iter().any(|row| row.value.contains("Example GPU")));
        assert!(rows
            .iter()
            .all(|row| !row.item.is_empty() && !row.value.is_empty()));
        assert!(rows.iter().any(|row| row.category.is_empty()));
        assert!(rows
            .windows(2)
            .all(|pair| pair[0].category.is_empty() || pair[0].category != pair[1].category));
    }
}
