//! 硬件信息模块
//! 使用纯 WinAPI 获取硬件信息

mod names;
mod presentation;
mod probes;
mod storage;
#[cfg(test)]
mod tests;
mod wmi;

pub use presentation::format_bytes;
use probes::read_registry_dword;
pub use wmi::registered_antivirus_names;
use wmi::*;

use names::is_placeholder;
pub use names::{beautify_gpu_name, beautify_manufacturer_name, beautify_memory_manufacturer};

use std::collections::HashMap;
use std::ffi::OsString;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStringExt;

use crate::tr;

use windows::core::{BSTR, PCWSTR, VARIANT};
use windows::Win32::Foundation::{CloseHandle, BOOL, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoInitializeSecurity, CoSetProxyBlanket, CoUninitialize,
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_AUTHN_LEVEL_DEFAULT, RPC_C_IMP_LEVEL_IMPERSONATE, SAFEARRAY,
};
use windows::Win32::System::Ioctl::{PropertyStandardQuery, STORAGE_PROPERTY_QUERY};
use windows::Win32::System::Ole::SafeArrayGetElement;
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    REG_VALUE_TYPE,
};
use windows::Win32::System::SystemInformation::{
    GetNativeSystemInfo, GlobalMemoryStatusEx, MEMORYSTATUSEX, SYSTEM_INFO,
};
use windows::Win32::System::Variant::{
    VARENUM, VT_ARRAY, VT_BSTR, VT_EMPTY, VT_I2, VT_I4, VT_I8, VT_NULL, VT_UI1, VT_UI2, VT_UI4,
    VT_UI8,
};
use windows::Win32::System::Wmi::{
    IEnumWbemClassObject, IWbemClassObject, IWbemLocator, IWbemServices, WbemLocator,
    WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
};
use windows::Win32::System::IO::DeviceIoControl;

/// 设备类型枚举
#[derive(Debug, Clone, Default, PartialEq)]
pub enum DeviceType {
    #[default]
    Unknown,
    Desktop,
    Laptop,
    Tablet,
    Server,
    Workstation,
}

impl std::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceType::Desktop => write!(f, "{}", tr!("台式机")),
            DeviceType::Laptop => write!(f, "{}", tr!("笔记本")),
            DeviceType::Tablet => write!(f, "{}", tr!("平板电脑")),
            DeviceType::Server => write!(f, "{}", tr!("服务器")),
            DeviceType::Workstation => write!(f, "{}", tr!("工作站")),
            DeviceType::Unknown => write!(f, "{}", tr!("未知")),
        }
    }
}

/// 电池信息
#[derive(Debug, Clone, Default)]
pub struct BatteryInfo {
    pub charge_percent: u8,
    pub is_charging: bool,
    pub is_ac_connected: bool,
    pub model: String,
    pub manufacturer: String,
    pub design_capacity_mwh: u32,
    pub full_charge_capacity_mwh: u32,
    pub current_capacity_mwh: u32,
}

/// CPU 信息
#[derive(Debug, Clone, Default)]
pub struct CpuInfo {
    pub name: String,
    pub manufacturer: String,
    pub cores: u32,
    pub logical_processors: u32,
    pub max_clock_speed: u32,
    pub current_clock_speed: u32,
    pub l2_cache_size: u32,
    pub l3_cache_size: u32,
    pub architecture: String,
    pub supports_ai: bool,
}

/// 内存条信息
#[derive(Debug, Clone, Default)]
pub struct MemoryStickInfo {
    pub capacity: u64,
    pub speed: u32,
    pub manufacturer: String,
    pub part_number: String,
    pub bank_label: String,
    pub device_locator: String,
    pub memory_type: String,
}

/// 内存信息
#[derive(Debug, Clone, Default)]
pub struct MemoryInfo {
    pub total_physical: u64,
    pub available_physical: u64,
    pub total_virtual: u64,
    pub available_virtual: u64,
    pub memory_load: u32,
    pub sticks: Vec<MemoryStickInfo>,
    pub slot_count: u32,
}

/// 主板信息
#[derive(Debug, Clone, Default)]
pub struct MotherboardInfo {
    pub manufacturer: String,
    pub product: String,
    pub version: String,
    pub serial_number: String,
}

/// BIOS 信息
#[derive(Debug, Clone, Default)]
pub struct BiosInfo {
    pub manufacturer: String,
    pub version: String,
    pub release_date: String,
    pub smbios_version: String,
}

/// 磁盘类型检测结果
#[derive(Debug, Clone, Copy, PartialEq)]
// Preserve the user-facing industry abbreviations.
#[allow(clippy::upper_case_acronyms)]
pub enum DiskMediaType {
    /// 固态硬盘
    SSD,
    /// 机械硬盘
    HDD,
    /// USB闪存盘（U盘）
    USBFlash,
    /// 无法确定
    Unknown,
}

/// 硬盘信息
#[derive(Debug, Clone, Default)]
pub struct DiskInfo {
    pub model: String,
    pub interface_type: String,
    pub media_type: String,
    pub size: u64,
    pub serial_number: String,
    pub firmware_revision: String,
    pub partitions: u32,
    pub bitlocker_status: BitLockerStatus,
    pub partition_style: String,
    pub is_ssd: bool,
    pub disk_index: u32,
}

/// BitLocker 加密状态
#[derive(Debug, Clone, Default, PartialEq)]
pub enum BitLockerStatus {
    #[default]
    Unknown,
    Encrypted,
    NotEncrypted,
    EncryptionInProgress,
    DecryptionInProgress,
}

/// 显卡信息
#[derive(Debug, Clone, Default)]
pub struct GpuInfo {
    pub name: String,
    pub adapter_compatibility: String,
    pub driver_version: String,
    pub driver_date: String,
    pub video_memory: u64,
    pub current_resolution: String,
    pub refresh_rate: u32,
    pub video_processor: String,
}

/// 操作系统信息
#[derive(Debug, Clone, Default)]
pub struct OsInfo {
    pub name: String,
    pub version: String,
    pub build_number: String,
    pub architecture: String,
    pub product_id: String,
    pub registered_owner: String,
    pub install_date: String,
}

/// 网络适配器信息
#[derive(Debug, Clone, Default)]
pub struct NetworkAdapterInfo {
    pub name: String,
    pub description: String,
    pub mac_address: String,
    pub ip_addresses: Vec<String>,
    pub adapter_type: String,
    pub status: String,
    pub speed: u64,
}

/// 完整硬件信息
#[derive(Debug, Clone, Default)]
pub struct HardwareInfo {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub motherboard: MotherboardInfo,
    pub bios: BiosInfo,
    pub disks: Vec<DiskInfo>,
    pub gpus: Vec<GpuInfo>,
    pub os: OsInfo,
    pub computer_name: String,
    pub computer_model: String,
    pub computer_manufacturer: String,
    pub network_adapters: Vec<NetworkAdapterInfo>,
    pub system_bitlocker_status: BitLockerStatus,
    pub system_serial_number: String,
    pub device_type: DeviceType,
    pub battery: Option<BatteryInfo>,
}

impl HardwareInfo {
    pub fn collect() -> Result<Self, Box<dyn std::error::Error>> {
        let mut info = HardwareInfo::default();
        Self::get_computer_info(&mut info);
        info.os = Self::get_os_info();
        info.cpu = Self::get_cpu_info();
        info.memory = Self::get_memory_info();
        info.motherboard = Self::get_motherboard_info();
        info.bios = Self::get_bios_info();
        info.disks = Self::get_disk_info();
        info.gpus = Self::get_gpu_info();
        // Reuse the toolbox collector so the hardware summary gets the same
        // 64-bit speeds and Windows 7 IP Helper fallbacks.
        info.network_adapters = crate::core::tool_network::get_detailed_network_info();
        info.system_bitlocker_status = Self::get_system_bitlocker_status();
        info.system_serial_number = Self::get_system_serial_number();
        info.device_type = Self::get_device_type();
        info.battery = Self::get_battery_info();
        Ok(info)
    }

    pub(crate) fn vm_hint(&self) -> Option<&'static str> {
        vm_hint(&self.computer_manufacturer, &self.computer_model)
    }
}

fn vm_hint(manufacturer: &str, model: &str) -> Option<&'static str> {
    let fingerprint = format!("{manufacturer} {model}").to_ascii_lowercase();
    if fingerprint.contains("vmware") {
        Some("VMware")
    } else if fingerprint.contains("virtualbox") || fingerprint.contains("innotek") {
        Some("VirtualBox")
    } else if fingerprint.contains("qemu") || fingerprint.contains("kvm") {
        Some("QEMU/KVM")
    } else if fingerprint.contains("parallels") {
        Some("Parallels")
    } else if fingerprint.contains("xen") {
        Some("Xen")
    } else if fingerprint.contains("microsoft corporation")
        && fingerprint.contains("virtual machine")
    {
        Some("Hyper-V")
    } else {
        None
    }
}

fn machine_environment_summary(manufacturer: &str, model: &str) -> String {
    match vm_hint(manufacturer, model) {
        Some(provider) => format!(
            "虚拟机 ({provider}; manufacturer={}; model={})",
            diagnostic_value(manufacturer),
            diagnostic_value(model)
        ),
        None => format!(
            "未检测到已知虚拟机特征（可能为实体机；manufacturer={}; model={}）",
            diagnostic_value(manufacturer),
            diagnostic_value(model)
        ),
    }
}

fn diagnostic_value(value: &str) -> &str {
    if value.trim().is_empty() {
        "未知"
    } else {
        value.trim()
    }
}
