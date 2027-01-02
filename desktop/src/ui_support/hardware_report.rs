// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/tools/hardware_inspector.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

//! Modeless, read-only detailed hardware inspector.

use crate::core::hardware_info::format_bytes;
use crate::core::hardware_inspector::HardwareInspectorSnapshot;
use windows::core::{w, PWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    RedrawWindow, HFONT, RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RDW_UPDATENOW,
};
use windows::Win32::UI::Controls::{
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT, LVITEMW, LVM_DELETEALLITEMS, LVM_INSERTCOLUMNW,
    LVM_INSERTITEMW, LVM_SETCOLUMNWIDTH, LVM_SETEXTENDEDLISTVIEWSTYLE, LVS_EX_DOUBLEBUFFER,
    LVS_EX_FULLROWSELECT, LVS_EX_INFOTIP, LVS_REPORT, LVS_SHOWSELALWAYS,
};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, MoveWindow, SendMessageW, BS_OWNERDRAW, WM_GETFONT, WS_BORDER, WS_TABSTOP,
};

#[derive(Clone, Debug)]
struct DetailRow {
    group: String,
    item: String,
    value: String,
}

impl DetailRow {
    fn new(group: impl Into<String>, item: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            group: group.into(),
            item: item.into(),
            value: value.into(),
        }
    }
}

fn overview_rows(snapshot: &HardwareInspectorSnapshot) -> Vec<DetailRow> {
    let info = &snapshot.base;
    vec![
        DetailRow::new(
            crate::tr!("系统"),
            crate::tr!("计算机"),
            join_nonempty(&[&info.computer_manufacturer, &info.computer_model]),
        ),
        DetailRow::new(
            crate::tr!("系统"),
            crate::tr!("序列号"),
            display_value(&info.system_serial_number),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("型号"),
            display_value(first_nonempty(&snapshot.cpuid.brand, &info.cpu.name)),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("核心 / 逻辑处理器"),
            format!("{} / {}", info.cpu.cores, info.cpu.logical_processors),
        ),
        DetailRow::new(
            crate::tr!("内存"),
            crate::tr!("总容量"),
            format_bytes(info.memory.total_physical),
        ),
        DetailRow::new(
            crate::tr!("内存"),
            crate::tr!("已安装模块"),
            snapshot.smbios.memory_modules.len().to_string(),
        ),
        DetailRow::new(
            crate::tr!("显卡"),
            crate::tr!("适配器数量"),
            snapshot.graphics.len().max(info.gpus.len()).to_string(),
        ),
        DetailRow::new(
            crate::tr!("存储设备"),
            crate::tr!("物理磁盘数量"),
            snapshot.disks.len().to_string(),
        ),
    ]
}

fn cpu_rows(snapshot: &HardwareInspectorSnapshot) -> Vec<DetailRow> {
    let cpu = &snapshot.base.cpu;
    let cpuid = &snapshot.cpuid;
    vec![
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("型号"),
            display_value(first_nonempty(&cpuid.brand, &cpu.name)),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("CPUID 厂商"),
            display_value(first_nonempty(&cpuid.vendor, &cpu.manufacturer)),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            "Family / Model / Stepping",
            format!("{} / {} / {}", cpuid.family, cpuid.model, cpuid.stepping),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("微架构 / 代号"),
            display_value(&cpuid.microarchitecture),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("制程"),
            display_value(&cpuid.process_node),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("架构"),
            display_value(&cpu.architecture),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("核心 / 逻辑处理器"),
            format!("{} / {}", cpu.cores, cpu.logical_processors),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("当前 / 最大频率"),
            format!(
                "{} MHz / {} MHz",
                cpu.current_clock_speed, cpu.max_clock_speed
            ),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("L2 / L3 缓存"),
            format!(
                "{} / {}",
                format_l2_cache(cpu.cores, cpu.l2_cache_size, cpuid.l2_cache_bytes),
                format_cache(cpu.l3_cache_size, cpuid.l3_cache_bytes)
            ),
        ),
        DetailRow::new(
            crate::tr!("处理器"),
            crate::tr!("指令集"),
            if cpuid.features.is_empty() {
                crate::tr!("无法读取")
            } else {
                cpuid.features.join(", ")
            },
        ),
    ]
}

fn mainboard_rows(snapshot: &HardwareInspectorSnapshot) -> Vec<DetailRow> {
    let board = &snapshot.base.motherboard;
    let bios = &snapshot.base.bios;
    let smbios = &snapshot.smbios;
    vec![
        DetailRow::new(
            crate::tr!("主板"),
            crate::tr!("制造商"),
            display_value(first_nonempty(
                &smbios.board_manufacturer,
                &board.manufacturer,
            )),
        ),
        DetailRow::new(
            crate::tr!("主板"),
            crate::tr!("型号"),
            display_value(first_nonempty(&smbios.board_product, &board.product)),
        ),
        DetailRow::new(
            crate::tr!("主板"),
            crate::tr!("版本"),
            display_value(first_nonempty(&smbios.board_version, &board.version)),
        ),
        DetailRow::new(
            crate::tr!("主板"),
            crate::tr!("序列号"),
            display_value(first_nonempty(&smbios.board_serial, &board.serial_number)),
        ),
        DetailRow::new(
            "BIOS",
            crate::tr!("制造商"),
            display_value(first_nonempty(&smbios.bios_vendor, &bios.manufacturer)),
        ),
        DetailRow::new(
            "BIOS",
            crate::tr!("固件版本"),
            display_value(first_nonempty(&smbios.bios_version, &bios.version)),
        ),
        DetailRow::new(
            "BIOS",
            crate::tr!("发布日期"),
            display_value(first_nonempty(&smbios.bios_date, &bios.release_date)),
        ),
        DetailRow::new(
            "SMBIOS",
            crate::tr!("版本"),
            if smbios.major_version == 0 {
                display_value(&bios.smbios_version)
            } else {
                format!("{}.{}", smbios.major_version, smbios.minor_version)
            },
        ),
    ]
}

fn memory_rows(snapshot: &HardwareInspectorSnapshot) -> Vec<DetailRow> {
    let memory = &snapshot.base.memory;
    let mut rows = vec![
        DetailRow::new(
            crate::tr!("内存"),
            crate::tr!("总容量"),
            format_bytes(memory.total_physical),
        ),
        DetailRow::new(
            crate::tr!("内存"),
            crate::tr!("可用容量"),
            format_bytes(memory.available_physical),
        ),
        DetailRow::new(
            crate::tr!("内存"),
            crate::tr!("使用率"),
            format!("{}%", memory.memory_load),
        ),
        DetailRow::new(
            crate::tr!("内存"),
            crate::tr!("插槽数量"),
            memory.slot_count.to_string(),
        ),
    ];
    if snapshot.smbios.memory_modules.is_empty() {
        rows.push(DetailRow::new(
            crate::tr!("内存模块"),
            crate::tr!("状态"),
            crate::tr!("固件未提供可用的 SMBIOS 内存模块信息。"),
        ));
        return rows;
    }
    for (index, module) in snapshot.smbios.memory_modules.iter().enumerate() {
        let group = crate::tr!("内存模块 {}", index + 1);
        rows.extend([
            DetailRow::new(
                &group,
                crate::tr!("位置 / Bank"),
                join_nonempty(&[&module.locator, &module.bank]),
            ),
            DetailRow::new(
                &group,
                crate::tr!("容量"),
                if module.size_bytes == 0 {
                    crate::tr!("无法读取")
                } else {
                    format_bytes(module.size_bytes)
                },
            ),
            DetailRow::new(
                &group,
                crate::tr!("类型"),
                display_value(&module.memory_type),
            ),
            DetailRow::new(
                &group,
                crate::tr!("标称 / 配置速度"),
                format!(
                    "{} MT/s / {} MT/s",
                    module.speed_mts, module.configured_speed_mts
                ),
            ),
            DetailRow::new(
                &group,
                crate::tr!("制造商"),
                display_value(&module.manufacturer),
            ),
            DetailRow::new(
                &group,
                crate::tr!("部件号"),
                display_value(&module.part_number),
            ),
            DetailRow::new(
                &group,
                crate::tr!("序列号"),
                display_value(&module.serial_number),
            ),
        ]);
    }
    rows
}

fn graphics_rows(snapshot: &HardwareInspectorSnapshot) -> Vec<DetailRow> {
    if snapshot.graphics.is_empty() {
        return snapshot
            .base
            .gpus
            .iter()
            .enumerate()
            .flat_map(|(index, gpu)| {
                let group = crate::tr!("显卡 {}", index + 1);
                [
                    DetailRow::new(&group, crate::tr!("型号"), display_value(&gpu.name)),
                    DetailRow::new(
                        &group,
                        crate::tr!("驱动版本"),
                        display_value(&gpu.driver_version),
                    ),
                    DetailRow::new(&group, crate::tr!("显存"), format_bytes(gpu.video_memory)),
                ]
            })
            .collect();
    }
    snapshot
        .graphics
        .iter()
        .enumerate()
        .flat_map(|(index, gpu)| {
            let group = crate::tr!("显卡 {}", index + 1);
            [
                DetailRow::new(&group, crate::tr!("型号"), display_value(&gpu.name)),
                DetailRow::new(
                    &group,
                    crate::tr!("核心代号 / 架构"),
                    display_value(&gpu.architecture),
                ),
                DetailRow::new(&group, crate::tr!("制程"), display_value(&gpu.process_node)),
                DetailRow::new(
                    &group,
                    crate::tr!("核心配置"),
                    display_value(&gpu.core_configuration),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("设备 ID"),
                    format!("{:04X}:{:04X}", gpu.vendor_id, gpu.device_id),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("子系统 ID"),
                    format!("{:08X}", gpu.subsystem_id),
                ),
                DetailRow::new(&group, crate::tr!("修订版本"), gpu.revision.to_string()),
                DetailRow::new(
                    &group,
                    crate::tr!("专用显存"),
                    format_bytes(gpu.dedicated_video_memory),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("共享系统内存"),
                    format_bytes(gpu.shared_system_memory),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("软件适配器"),
                    yes_no(gpu.software_adapter),
                ),
            ]
        })
        .collect()
}

fn format_cache(wmi_kib: u32, cpuid_bytes: u64) -> String {
    if wmi_kib != 0 {
        format!("{wmi_kib} KiB")
    } else if cpuid_bytes != 0 {
        format_bytes(cpuid_bytes)
    } else {
        crate::tr!("无法读取")
    }
}

fn format_l2_cache(cores: u32, wmi_kib: u32, cpuid_bytes_per_core: u64) -> String {
    if wmi_kib != 0 {
        return format!("{wmi_kib} KiB");
    }
    if cpuid_bytes_per_core == 0 {
        return crate::tr!("无法读取");
    }
    if cores > 1 {
        format!("{cores} × {}", format_bytes(cpuid_bytes_per_core))
    } else {
        format_bytes(cpuid_bytes_per_core)
    }
}

fn storage_rows(snapshot: &HardwareInspectorSnapshot) -> Vec<DetailRow> {
    if snapshot.disks.is_empty() {
        return vec![DetailRow::new(
            crate::tr!("存储设备"),
            crate::tr!("状态"),
            crate::tr!("没有读取到物理磁盘。"),
        )];
    }
    snapshot
        .disks
        .iter()
        .flat_map(|storage| {
            let disk = &storage.disk;
            let group = format!(
                "PhysicalDrive{} · {}",
                disk.disk_index,
                display_value(&disk.model)
            );
            let mut rows = vec![
                DetailRow::new(&group, crate::tr!("型号"), display_value(&disk.model)),
                DetailRow::new(&group, crate::tr!("总容量"), format_bytes(disk.size)),
                DetailRow::new(
                    &group,
                    crate::tr!("序列号"),
                    display_value(&disk.serial_number),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("固件版本"),
                    display_value(&disk.firmware_revision),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("接口类型"),
                    display_value(&disk.interface_type),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("介质类型"),
                    display_value(&disk.media_type),
                ),
                DetailRow::new(
                    &group,
                    crate::tr!("分区表"),
                    display_value(&disk.partition_style),
                ),
                DetailRow::new(&group, crate::tr!("分区数量"), disk.partitions.to_string()),
                DetailRow::new(&group, "TRIM", optional_yes_no(storage.trim_enabled)),
                DetailRow::new(
                    &group,
                    crate::tr!("寻道惩罚"),
                    optional_yes_no(storage.incurs_seek_penalty),
                ),
            ];
            if let Some(health) = &storage.nvme_health {
                rows.extend([
                    DetailRow::new(
                        &group,
                        crate::tr!("健康度"),
                        format!("{}%", health.health_percentage),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("温度"),
                        health.temperature_celsius.map_or_else(
                            || crate::tr!("无法读取"),
                            |temperature| format!("{temperature} °C"),
                        ),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("累计读取"),
                        format_large_bytes(health.data_read_bytes),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("累计写入"),
                        format_large_bytes(health.data_written_bytes),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("通电时间"),
                        crate::tr!("{} 小时", health.power_on_hours),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("通电次数"),
                        health.power_cycles.to_string(),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("非正常关机"),
                        health.unsafe_shutdowns.to_string(),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("介质错误"),
                        health.media_errors.to_string(),
                    ),
                    DetailRow::new(
                        &group,
                        crate::tr!("严重警告标志"),
                        format!("0x{:02X}", health.critical_warning),
                    ),
                ]);
            } else {
                rows.push(DetailRow::new(
                    &group,
                    crate::tr!("S.M.A.R.T. 健康属性"),
                    crate::tr!("设备没有通过 Windows 标准 NVMe 协议通道返回健康日志。"),
                ));
            }
            rows
        })
        .collect()
}

fn format_large_bytes(bytes: u128) -> String {
    const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

fn first_nonempty<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.trim().is_empty() {
        second
    } else {
        first
    }
}

fn join_nonempty(values: &[&str]) -> String {
    let joined = values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    display_value(&joined)
}

fn display_value(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() || value.eq_ignore_ascii_case("unknown") {
        crate::tr!("无法读取")
    } else {
        value.to_owned()
    }
}

fn yes_no(value: bool) -> String {
    if value {
        crate::tr!("是")
    } else {
        crate::tr!("否")
    }
}

fn optional_yes_no(value: Option<bool>) -> String {
    value.map_or_else(|| crate::tr!("无法读取"), yes_no)
}

/// 新界面用：全部行（分类, 项目, 内容）。概览里与详细分组同名的摘要行（如显卡数量）不重复列出，
/// 其余概览行（如操作系统）放在最前面；详细分组的顺序与经典界面相同。
pub(crate) fn report_rows(snapshot: &HardwareInspectorSnapshot) -> Vec<(String, String, String)> {
    let detailed: Vec<DetailRow> = [
        cpu_rows(snapshot),
        mainboard_rows(snapshot),
        memory_rows(snapshot),
        graphics_rows(snapshot),
        storage_rows(snapshot),
    ]
    .into_iter()
    .flatten()
    .collect();
    let groups: std::collections::HashSet<String> =
        detailed.iter().map(|row| row.group.clone()).collect();
    overview_rows(snapshot)
        .into_iter()
        .filter(|row| !groups.contains(&row.group))
        .chain(detailed)
        .map(|row| (row.group, row.item, row.value))
        .collect()
}

// ---- 以下测试从旧界面移过来（只保留仍然适用的） ----
#[cfg(test)]
mod tests {
    // @item use super::*;
    use super::*;

    // @item empty_values_are_never_presented_as_valid_inventory
    #[test]
    fn empty_values_are_never_presented_as_valid_inventory() {
        assert_eq!(display_value(""), crate::tr!("无法读取"));
        assert_eq!(display_value("Unknown"), crate::tr!("无法读取"));
        assert_eq!(display_value("RTX 4090"), "RTX 4090");
    }
}
