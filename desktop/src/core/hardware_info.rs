// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 硬件信息模块
//! 使用纯 WinAPI 获取硬件信息

mod names;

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
    ENUM_DISPLAY_SETTINGS_MODE,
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

#[cfg(test)]
#[repr(C)]
#[allow(non_snake_case, dead_code)]
#[derive(Clone, Copy)]
struct STORAGE_DEVICE_DESCRIPTOR_HEADER {
    Version: u32,
    Size: u32,
    DeviceType: u8,
    DeviceTypeModifier: u8,
    RemovableMedia: u8,
    CommandQueueing: u8,
    VendorIdOffset: u32,
    ProductIdOffset: u32,
    ProductRevisionOffset: u32,
    SerialNumberOffset: u32,
    BusType: u32,
    RawPropertiesLength: u32,
}

#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
struct ParsedStorageDeviceDescriptor {
    model: String,
    serial_number: String,
    firmware_revision: String,
    bus_type: u32,
    removable_media: bool,
}

#[cfg(test)]
fn descriptor_string(buffer: &[u8], offset: u32, upper_bound: usize) -> String {
    let offset = offset as usize;
    if offset == 0 || offset >= upper_bound {
        return String::new();
    }
    let bounded = &buffer[offset..upper_bound];
    let Some(end) = bounded.iter().position(|&byte| byte == 0) else {
        return String::new();
    };
    String::from_utf8_lossy(&bounded[..end]).trim().to_string()
}

#[cfg(test)]
fn parse_storage_device_descriptor(
    buffer: &[u8],
    bytes_returned: u32,
) -> Option<ParsedStorageDeviceDescriptor> {
    let fixed_header_size = size_of::<STORAGE_DEVICE_DESCRIPTOR_HEADER>();
    let returned_len = (bytes_returned as usize).min(buffer.len());
    if returned_len < fixed_header_size {
        return None;
    }

    let descriptor = unsafe {
        std::ptr::read_unaligned(buffer.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR_HEADER>())
    };
    let declared_size = descriptor.Size as usize;
    if declared_size < fixed_header_size {
        return None;
    }

    // Drivers may report a descriptor larger than the caller's buffer. Never
    // allow offsets or terminator searches beyond bytes actually returned.
    let upper_bound = returned_len.min(declared_size).min(buffer.len());
    Some(ParsedStorageDeviceDescriptor {
        model: descriptor_string(buffer, descriptor.ProductIdOffset, upper_bound),
        serial_number: descriptor_string(buffer, descriptor.SerialNumberOffset, upper_bound),
        firmware_revision: descriptor_string(buffer, descriptor.ProductRevisionOffset, upper_bound),
        bus_type: descriptor.BusType,
        removable_media: descriptor.RemovableMedia != 0,
    })
}

#[repr(C)]
#[allow(non_snake_case, dead_code)]
struct SYSTEM_POWER_STATUS {
    ACLineStatus: u8,
    BatteryFlag: u8,
    BatteryLifePercent: u8,
    SystemStatusFlag: u8,
    BatteryLifeTime: u32,
    BatteryFullLifeTime: u32,
}

// ============================================================================
// WMI 辅助模块 - 纯 WinAPI COM 实现
// ============================================================================

/// WMI 连接管理器
/// 用于执行 WMI 查询，替代 wmic 命令行工具
struct WmiConnection {
    services: IWbemServices,
}

/// COM 初始化守卫，确保 COM 正确初始化和清理
struct ComInitGuard {
    initialized: bool,
}

impl ComInitGuard {
    fn new() -> Self {
        let initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
        if initialized {
            let _ = unsafe {
                CoInitializeSecurity(
                    None,
                    -1,
                    None,
                    None,
                    RPC_C_AUTHN_LEVEL_DEFAULT,
                    RPC_C_IMP_LEVEL_IMPERSONATE,
                    None,
                    EOAC_NONE,
                    None,
                )
            };
        }
        Self { initialized }
    }
}

impl Drop for ComInitGuard {
    fn drop(&mut self) {
        if self.initialized {
            unsafe { CoUninitialize() };
        }
    }
}

// RPC 常量定义
const RPC_C_AUTHN_DEFAULT: u32 = 0xFFFFFFFF;
const RPC_C_AUTHZ_NONE: u32 = 0;

impl WmiConnection {
    /// 连接到指定的 WMI 命名空间
    fn connect(namespace: &str) -> Option<Self> {
        unsafe {
            let locator: IWbemLocator =
                CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;

            let namespace_bstr = BSTR::from(namespace);
            let services = locator
                .ConnectServer(
                    &namespace_bstr,
                    &BSTR::new(),
                    &BSTR::new(),
                    &BSTR::new(),
                    0,
                    &BSTR::new(),
                    None,
                )
                .ok()?;

            // CoSetProxyBlanket 正确的 8 个参数:
            // pproxy, dwauthnsvc, dwauthzsvc, pserverprincname, dwauthnlevel, dwimplevel, pauthinfo, dwcapabilities
            CoSetProxyBlanket(
                &services,
                RPC_C_AUTHN_DEFAULT,         // dwauthnsvc - 身份验证服务
                RPC_C_AUTHZ_NONE,            // dwauthzsvc - 授权服务
                None,                        // pserverprincname - 服务器主体名称
                RPC_C_AUTHN_LEVEL_CALL,      // dwauthnlevel - 身份验证级别
                RPC_C_IMP_LEVEL_IMPERSONATE, // dwimplevel - 模拟级别
                None,                        // pauthinfo - 身份验证信息
                EOAC_NONE,                   // dwcapabilities - 能力标志
            )
            .ok()?;

            Some(Self { services })
        }
    }

    /// 连接到默认的 root\cimv2 命名空间
    fn connect_cimv2() -> Option<Self> {
        Self::connect("ROOT\\CIMV2")
    }

    /// 执行 WQL 查询
    fn query(&self, wql: &str) -> Option<WmiQueryResult> {
        unsafe {
            let query_lang = BSTR::from("WQL");
            let query_str = BSTR::from(wql);

            let enumerator = self
                .services
                .ExecQuery(
                    &query_lang,
                    &query_str,
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                    None,
                )
                .ok()?;

            Some(WmiQueryResult { enumerator })
        }
    }
}

/// WMI 查询结果迭代器
struct WmiQueryResult {
    enumerator: IEnumWbemClassObject,
}

impl Iterator for WmiQueryResult {
    type Item = WmiObject;

    fn next(&mut self) -> Option<Self::Item> {
        unsafe {
            let mut objects: [Option<IWbemClassObject>; 1] = [None];
            let mut returned: u32 = 0;

            let result = self.enumerator.Next(
                5000, // 5秒超时，避免无限等待
                &mut objects,
                &mut returned,
            );

            if result.is_ok() && returned > 0 {
                objects[0].take().map(|obj| WmiObject { inner: obj })
            } else {
                None
            }
        }
    }
}

/// WMI 对象包装器
struct WmiObject {
    inner: IWbemClassObject,
}

impl WmiObject {
    /// 获取字符串属性
    fn get_string(&self, property: &str) -> Option<String> {
        unsafe {
            let prop_name = BSTR::from(property);
            let mut value = VARIANT::default();

            if self
                .inner
                .Get(&prop_name, 0, &mut value, None, None)
                .is_ok()
            {
                variant_to_string(&value)
            } else {
                None
            }
        }
    }

    /// 获取 u32 属性
    fn get_u32(&self, property: &str) -> Option<u32> {
        unsafe {
            let prop_name = BSTR::from(property);
            let mut value = VARIANT::default();

            if self
                .inner
                .Get(&prop_name, 0, &mut value, None, None)
                .is_ok()
            {
                variant_to_u32(&value)
            } else {
                None
            }
        }
    }

    /// 获取布尔属性
    fn get_bool(&self, property: &str) -> Option<bool> {
        unsafe {
            let prop_name = BSTR::from(property);
            let mut value = VARIANT::default();
            self.inner.Get(&prop_name, 0, &mut value, None, None).ok()?;
            bool::try_from(&value).ok()
        }
    }

    /// 获取 u64 属性
    fn get_u64(&self, property: &str) -> Option<u64> {
        unsafe {
            let prop_name = BSTR::from(property);
            let mut value = VARIANT::default();

            if self
                .inner
                .Get(&prop_name, 0, &mut value, None, None)
                .is_ok()
            {
                variant_to_u64(&value)
            } else {
                None
            }
        }
    }

    /// 获取 u16 数组属性（用于 ChassisTypes）
    fn get_u16_array(&self, property: &str) -> Option<Vec<u16>> {
        unsafe {
            let prop_name = BSTR::from(property);
            let mut value = VARIANT::default();

            if self
                .inner
                .Get(&prop_name, 0, &mut value, None, None)
                .is_ok()
            {
                variant_to_u16_array(&value)
            } else {
                None
            }
        }
    }
}

/// 从 VARIANT 获取 vt 字段的辅助函数
/// 通过直接访问 VARIANT 的内存布局来获取类型标记
#[inline]
fn get_variant_vt(var: &VARIANT) -> VARENUM {
    unsafe {
        // VARIANT 结构的内存布局：前 2 字节是 vt (VARENUM)
        // 参考：https://docs.microsoft.com/en-us/windows/win32/api/oaidl/ns-oaidl-variant
        let var_ptr = var as *const VARIANT as *const u16;
        VARENUM(*var_ptr)
    }
}

/// 将 VARIANT 转换为字符串
fn variant_to_string(var: &VARIANT) -> Option<String> {
    let vt = get_variant_vt(var);

    if vt == VT_NULL || vt == VT_EMPTY {
        return None;
    }

    if vt == VT_BSTR {
        // 使用 TryFrom 转换
        if let Ok(bstr) = BSTR::try_from(var) {
            if bstr.is_empty() {
                return None;
            }
            return Some(bstr.to_string());
        }
        return None;
    }

    // 尝试将其他类型转换为字符串
    if vt == VT_I4 {
        if let Ok(val) = i32::try_from(var) {
            return Some(val.to_string());
        }
    }

    if vt == VT_UI4 {
        if let Ok(val) = u32::try_from(var) {
            return Some(val.to_string());
        }
    }

    if vt == VT_I2 {
        if let Ok(val) = i16::try_from(var) {
            return Some(val.to_string());
        }
    }

    if vt == VT_UI2 {
        if let Ok(val) = u16::try_from(var) {
            return Some(val.to_string());
        }
    }

    None
}

/// 将 VARIANT 转换为 u32
fn variant_to_u32(var: &VARIANT) -> Option<u32> {
    let vt = get_variant_vt(var);

    if vt == VT_NULL || vt == VT_EMPTY {
        return None;
    }

    if vt == VT_I4 {
        if let Ok(val) = i32::try_from(var) {
            return Some(val as u32);
        }
    }

    if vt == VT_UI4 {
        if let Ok(val) = u32::try_from(var) {
            return Some(val);
        }
    }

    if vt == VT_I2 {
        if let Ok(val) = i16::try_from(var) {
            return Some(val as u32);
        }
    }

    if vt == VT_UI2 {
        if let Ok(val) = u16::try_from(var) {
            return Some(val as u32);
        }
    }

    if vt == VT_UI1 {
        // 对于 VT_UI1 (u8)，windows-rs 可能没有直接的 TryFrom
        // 尝试通过其他方式获取
        unsafe {
            // 使用原始内存访问作为后备
            let ptr = var as *const VARIANT as *const u8;
            let data_offset = 8; // VARIANT 数据部分的偏移量
            return Some(*ptr.add(data_offset) as u32);
        }
    }

    if vt == VT_BSTR {
        if let Ok(bstr) = BSTR::try_from(var) {
            return bstr.to_string().parse().ok();
        }
    }

    None
}

/// 将 VARIANT 转换为 u64
fn variant_to_u64(var: &VARIANT) -> Option<u64> {
    let vt = get_variant_vt(var);

    if vt == VT_NULL || vt == VT_EMPTY {
        return None;
    }

    if vt == VT_I4 {
        if let Ok(val) = i32::try_from(var) {
            return Some(val as u64);
        }
    }

    if vt == VT_UI4 {
        if let Ok(val) = u32::try_from(var) {
            return Some(val as u64);
        }
    }

    if vt == VT_I8 {
        if let Ok(val) = i64::try_from(var) {
            return Some(val as u64);
        }
    }

    if vt == VT_UI8 {
        if let Ok(val) = u64::try_from(var) {
            return Some(val);
        }
    }

    if vt == VT_BSTR {
        if let Ok(bstr) = BSTR::try_from(var) {
            return bstr.to_string().parse().ok();
        }
    }

    None
}

/// 将 VARIANT 转换为 u16 数组
fn variant_to_u16_array(var: &VARIANT) -> Option<Vec<u16>> {
    unsafe {
        let vt = get_variant_vt(var);

        // 检查是否为数组类型 VT_ARRAY | VT_I2 或 VT_ARRAY | VT_UI2
        let is_array = (vt.0 & VT_ARRAY.0) != 0;

        if !is_array {
            // 不是数组，尝试作为单个值处理
            if let Some(val) = variant_to_u32(var) {
                return Some(vec![val as u16]);
            }
            return None;
        }

        // 获取 SAFEARRAY 指针
        // VARIANT 内部结构: vt(2) + wReserved1(2) + wReserved2(2) + wReserved3(2) + data(8 on x64)
        // 数据部分是一个联合体，对于数组类型，它包含一个 SAFEARRAY 指针
        let var_ptr = var as *const VARIANT as *const u8;
        let parray_ptr = var_ptr.add(8) as *const *mut SAFEARRAY;
        let parray = *parray_ptr;

        if parray.is_null() {
            return None;
        }

        let sa = &*parray;
        let lower_bound = sa.rgsabound[0].lLbound;
        let count = sa.rgsabound[0].cElements as i32;

        let mut result = Vec::with_capacity(count as usize);

        for i in 0..count {
            let mut element: i32 = 0;
            let index = lower_bound + i;
            if SafeArrayGetElement(parray, &index, &mut element as *mut _ as *mut _).is_ok() {
                result.push(element as u16);
            }
        }

        if result.is_empty() {
            None
        } else {
            Some(result)
        }
    }
}

// ============================================================================
// 使用 WMI 获取硬件信息的函数
// ============================================================================

/// 正被“统一写入筛选器”（UWF）保护的盘，如 `C:`。
///
/// 只有企业版、教育版和 IoT 企业版有这个功能，学校机房、展示机常开着：对这些盘的写入都放在临时层里，重启后
/// 全部丢掉。没有安装这个功能时命名空间不存在，直接返回空。
/// <https://learn.microsoft.com/windows/configuration/unified-write-filter/>
pub fn write_filter_volumes() -> Vec<String> {
    let _com = ComInitGuard::new();
    let Some(wmi) = WmiConnection::connect(r"ROOT\StandardCimv2\embedded") else {
        return Vec::new();
    };
    let enabled = wmi
        .query("SELECT CurrentEnabled FROM UWF_Filter")
        .is_some_and(|mut found| found.any(|item| item.get_bool("CurrentEnabled") == Some(true)));
    if !enabled {
        return Vec::new();
    }
    wmi.query("SELECT DriveLetter, Protected FROM UWF_Volume WHERE CurrentSession = TRUE")
        .into_iter()
        .flatten()
        .filter(|item| item.get_bool("Protected") == Some(true))
        .filter_map(|item| item.get_string("DriveLetter"))
        .collect()
}

/// 使用 WMI 获取内存条信息
fn get_memory_sticks_wmi() -> Vec<MemoryStickInfo> {
    let _com = ComInitGuard::new();

    let mut sticks = Vec::new();

    let Some(wmi) = WmiConnection::connect_cimv2() else {
        return sticks;
    };

    let Some(result) = wmi.query("SELECT BankLabel, Capacity, Manufacturer, PartNumber, Speed, DeviceLocator, SMBIOSMemoryType FROM Win32_PhysicalMemory") else {
        return sticks;
    };

    for obj in result {
        let capacity = obj.get_u64("Capacity").unwrap_or(0);
        if capacity == 0 {
            continue;
        }

        let bank_label = obj.get_string("BankLabel").unwrap_or_default();
        let manufacturer = obj.get_string("Manufacturer").unwrap_or_default();
        let part_number = obj
            .get_string("PartNumber")
            .unwrap_or_default()
            .trim()
            .to_string();
        let speed = obj.get_u32("Speed").unwrap_or(0);
        let device_locator = obj.get_string("DeviceLocator").unwrap_or_default();
        let smbios_memory_type = obj.get_u32("SMBIOSMemoryType").unwrap_or(0);

        let memory_type = match smbios_memory_type {
            20 => "DDR".to_string(),
            21 => "DDR2".to_string(),
            24 => "DDR3".to_string(),
            26 => "DDR4".to_string(),
            34 => "DDR5".to_string(),
            _ => String::new(),
        };

        sticks.push(MemoryStickInfo {
            capacity,
            speed,
            manufacturer,
            part_number,
            bank_label,
            device_locator,
            memory_type,
        });
    }

    sticks
}

/// 使用 WMI 获取内存插槽数
fn get_memory_slot_count_wmi() -> u32 {
    let _com = ComInitGuard::new();

    let Some(wmi) = WmiConnection::connect_cimv2() else {
        return 0;
    };

    let Some(result) = wmi.query("SELECT MemoryDevices FROM Win32_PhysicalMemoryArray") else {
        return 0;
    };

    for obj in result {
        if let Some(slots) = obj.get_u32("MemoryDevices") {
            // Spoofed or corrupt SMBIOS tables report values such as 37008; no board has more
            // than a few dozen DIMM slots.
            if slots > 0 && slots <= 128 {
                return slots;
            }
            if slots > 128 {
                log::warn!("[HARDWARE] SMBIOS 报告的内存插槽数 {slots} 不合理，改用实际内存条数量");
            }
        }
    }

    0
}

/// 使用 WMI 获取主板序列号
fn get_baseboard_serial_wmi() -> Option<String> {
    let _com = ComInitGuard::new();

    let wmi = WmiConnection::connect_cimv2()?;
    let result = wmi.query("SELECT SerialNumber FROM Win32_BaseBoard")?;

    for obj in result {
        if let Some(serial) = obj.get_string("SerialNumber") {
            let serial = serial.trim().to_string();
            if !serial.is_empty() && !is_placeholder(&serial) {
                return Some(serial);
            }
        }
    }

    None
}

/// 使用 WMI 获取 BIOS 序列号
fn get_bios_serial_wmi() -> Option<String> {
    let _com = ComInitGuard::new();

    let wmi = WmiConnection::connect_cimv2()?;
    let result = wmi.query("SELECT SerialNumber FROM Win32_BIOS")?;

    for obj in result {
        if let Some(serial) = obj.get_string("SerialNumber") {
            let serial = serial.trim().to_string();
            if !serial.is_empty() && !is_placeholder(&serial) {
                return Some(serial);
            }
        }
    }

    None
}

/// 使用 WMI 获取机箱类型
fn get_chassis_types_wmi() -> Option<Vec<u16>> {
    let _com = ComInitGuard::new();

    let wmi = WmiConnection::connect_cimv2()?;
    let result = wmi.query("SELECT ChassisTypes FROM Win32_SystemEnclosure")?;

    for obj in result {
        if let Some(types) = obj.get_u16_array("ChassisTypes") {
            if !types.is_empty() {
                return Some(types);
            }
        }
    }

    None
}

/// 使用 WMI 获取电池信息
fn get_battery_wmi_info() -> (Option<u32>, Option<u32>, Option<String>) {
    let _com = ComInitGuard::new();

    let Some(wmi) = WmiConnection::connect_cimv2() else {
        return (None, None, None);
    };

    let Some(result) =
        wmi.query("SELECT DesignCapacity, FullChargeCapacity, Name FROM Win32_Battery")
    else {
        return (None, None, None);
    };

    if let Some(obj) = result.into_iter().next() {
        let design_capacity = obj.get_u32("DesignCapacity");
        let full_charge_capacity = obj.get_u32("FullChargeCapacity");
        let name = obj.get_string("Name");
        return (design_capacity, full_charge_capacity, name);
    }

    (None, None, None)
}

/// 使用 WMI 获取便携电池制造商
fn get_portable_battery_manufacturer_wmi() -> Option<String> {
    let _com = ComInitGuard::new();

    let wmi = WmiConnection::connect_cimv2()?;
    let result = wmi.query("SELECT Manufacturer FROM Win32_PortableBattery")?;

    for obj in result {
        if let Some(mfr) = obj.get_string("Manufacturer") {
            let mfr = mfr.trim().to_string();
            if !mfr.is_empty() {
                return Some(mfr);
            }
        }
    }

    None
}

/// 读不到物理磁盘库存时（没有管理员权限）用 WMI 的 Win32_DiskDrive 列出磁盘：型号、接口、容量、序列号、分区数
fn get_disks_wmi_fallback() -> Vec<DiskInfo> {
    let _com = ComInitGuard::new();
    let Some(wmi) = WmiConnection::connect_cimv2() else {
        return Vec::new();
    };
    let Some(result) = wmi.query(
        "SELECT Index, Model, Size, InterfaceType, MediaType, SerialNumber, FirmwareRevision, Partitions FROM Win32_DiskDrive",
    ) else {
        return Vec::new();
    };
    let mut disks: Vec<DiskInfo> = result
        .into_iter()
        .filter_map(|obj| {
            let index = obj.get_u32("Index")?;
            let model = obj
                .get_string("Model")
                .unwrap_or_default()
                .trim()
                .to_string();
            let interface_type = obj.get_string("InterfaceType").unwrap_or_default();
            let media = obj.get_string("MediaType").unwrap_or_default();
            Some(DiskInfo {
                is_ssd: detect_disk_is_ssd(index, &model, &interface_type),
                media_type: if media.contains("Removable") || media.contains("External") {
                    "可移动".to_string()
                } else {
                    "固定".to_string()
                },
                size: obj.get_u64("Size").unwrap_or(0),
                serial_number: obj
                    .get_string("SerialNumber")
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
                firmware_revision: obj
                    .get_string("FirmwareRevision")
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
                partitions: obj.get_u32("Partitions").unwrap_or(0),
                disk_index: index,
                model,
                interface_type,
                ..DiskInfo::default()
            })
        })
        .collect();
    disks.sort_by_key(|d| d.disk_index);
    disks
}

/// 使用 WMI 获取磁盘大小信息
fn get_disk_sizes_wmi() -> HashMap<u32, u64> {
    let _com = ComInitGuard::new();

    let mut sizes = HashMap::new();

    let Some(wmi) = WmiConnection::connect_cimv2() else {
        return sizes;
    };

    let Some(result) = wmi.query("SELECT Index, Size FROM Win32_DiskDrive") else {
        return sizes;
    };

    for obj in result {
        if let (Some(index), Some(size)) = (obj.get_u32("Index"), obj.get_u64("Size")) {
            sizes.insert(index, size);
        }
    }

    sizes
}

/// 使用 WMI 获取 BitLocker 加密状态
/// 通过 Win32_EncryptableVolume 类查询（需要管理员权限）
fn get_bitlocker_status_wmi(drive_letter: &str) -> BitLockerStatus {
    let _com = ComInitGuard::new();

    // BitLocker 信息在 root\cimv2\Security\MicrosoftVolumeEncryption 命名空间
    let Some(wmi) = WmiConnection::connect("ROOT\\CIMV2\\Security\\MicrosoftVolumeEncryption")
    else {
        // 尝试备用方法：通过注册表检查
        return get_bitlocker_status_registry(drive_letter);
    };

    // 格式化驱动器路径为 WMI 查询格式
    let drive = if drive_letter.ends_with(':') {
        drive_letter.to_uppercase()
    } else {
        format!("{}:", drive_letter.to_uppercase())
    };

    let query = format!(
        "SELECT ProtectionStatus, ConversionStatus FROM Win32_EncryptableVolume WHERE DriveLetter = '{}'",
        drive
    );

    let Some(result) = wmi.query(&query) else {
        return get_bitlocker_status_registry(drive_letter);
    };

    if let Some(obj) = result.into_iter().next() {
        // ProtectionStatus:
        // 0 = 保护关闭
        // 1 = 保护开启
        // 2 = 未知
        let protection_status = obj.get_u32("ProtectionStatus").unwrap_or(2);

        // ConversionStatus:
        // 0 = 完全解密
        // 1 = 完全加密
        // 2 = 正在加密
        // 3 = 正在解密
        // 4 = 已暂停加密
        // 5 = 已暂停解密
        let conversion_status = obj.get_u32("ConversionStatus").unwrap_or(0);

        return match conversion_status {
            1 => BitLockerStatus::Encrypted,
            2 | 4 => BitLockerStatus::EncryptionInProgress,
            3 | 5 => BitLockerStatus::DecryptionInProgress,
            0 => {
                // 完全解密，但检查保护状态
                if protection_status == 1 {
                    BitLockerStatus::Encrypted
                } else {
                    BitLockerStatus::NotEncrypted
                }
            }
            _ => BitLockerStatus::Unknown,
        };
    }

    get_bitlocker_status_registry(drive_letter)
}

/// 通过注册表备用检查 BitLocker 状态
fn get_bitlocker_status_registry(drive_letter: &str) -> BitLockerStatus {
    // 尝试通过注册表检查 BitLocker 状态
    // 这是一个备用方法，当 WMI 查询失败时使用

    let drive = if drive_letter.ends_with(':') {
        &drive_letter[..1]
    } else {
        drive_letter
    };

    let subkey = format!(
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\BitLocker\\Volumes\\{}",
        drive
    );

    if let Some(protection_type) =
        read_registry_dword(HKEY_LOCAL_MACHINE, &subkey, "ProtectionType")
    {
        return match protection_type {
            0 => BitLockerStatus::NotEncrypted,
            1 | 2 => BitLockerStatus::Encrypted,
            _ => BitLockerStatus::Unknown,
        };
    }

    // 检查 FVE (Full Volume Encryption) 注册表项
    let fve_subkey = format!(
        "SYSTEM\\CurrentControlSet\\Control\\FVE\\OSBitLocker\\{}",
        drive.to_uppercase()
    );

    if read_registry_dword(HKEY_LOCAL_MACHINE, &fve_subkey, "Enabled").is_some() {
        return BitLockerStatus::Encrypted;
    }

    BitLockerStatus::Unknown
}

// ============================================================================
// HardwareInfo 实现
// ============================================================================

impl HardwareInfo {
    /// 正在虚拟机里运行
    pub fn is_virtual_machine(&self) -> bool {
        virtual_machine_provider(&self.computer_manufacturer, &self.computer_model).is_some()
    }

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

    pub fn to_formatted_text(
        &self,
        sys_info: Option<&crate::core::system_info::SystemInfo>,
    ) -> String {
        let mut lines = Vec::new();
        let arch_str = match self.os.architecture.as_str() {
            "64 位" => "X64",
            "32 位" => "X86",
            "ARM64" => "ARM64",
            _ => &self.os.architecture,
        };
        lines.push(tr!(
            "系统名称: {} {} [10.0.{} ({})]",
            self.os.name,
            arch_str,
            self.os.build_number,
            self.os.version
        ));
        lines.push(tr!("计算机名: {}", self.computer_name));
        if !self.os.install_date.is_empty() {
            lines.push(tr!("安装日期: {}", self.os.install_date));
        }
        let boot_mode = sys_info
            .map(|s| format!("{}", s.boot_mode))
            .unwrap_or_else(|| tr!("未知"));
        lines.push(tr!(
            "启动模式: {}  设备类型: {}",
            boot_mode,
            self.device_type
        ));
        let tpm_str = if let Some(s) = sys_info {
            if s.tpm_enabled {
                tr!("已开启 v{}", s.tpm_version)
            } else {
                tr!("未开启")
            }
        } else {
            tr!("未知")
        };
        let secure_boot_str = if let Some(s) = sys_info {
            if s.secure_boot {
                "已启用"
            } else {
                "未启用"
            }
        } else {
            "未知"
        };
        let bitlocker_str = match self.system_bitlocker_status {
            BitLockerStatus::Encrypted => "是",
            BitLockerStatus::NotEncrypted => "否",
            BitLockerStatus::EncryptionInProgress => "加密中",
            BitLockerStatus::DecryptionInProgress => "解密中",
            BitLockerStatus::Unknown => "未知",
        };
        lines.push(tr!(
            " TPM模块: {} 安全启动: {} BitLocker加密启动: {}",
            tpm_str,
            secure_boot_str,
            bitlocker_str
        ));
        let mfr_beautified = beautify_manufacturer_name(&self.computer_manufacturer);
        lines.push(tr!("电脑型号: {} {}", mfr_beautified, self.computer_model));
        lines.push(tr!("  制造商: {}", mfr_beautified));
        if !self.system_serial_number.is_empty() {
            lines.push(tr!("设备编号: {}", self.system_serial_number));
        }
        let mb_product =
            if !self.motherboard.product.is_empty() && !is_placeholder(&self.motherboard.product) {
                &self.motherboard.product
            } else {
                "未知"
            };
        lines.push(tr!("主板型号: {}", mb_product));
        let mb_serial = if !self.motherboard.serial_number.is_empty()
            && !is_placeholder(&self.motherboard.serial_number)
        {
            &self.motherboard.serial_number
        } else {
            "未知"
        };
        lines.push(tr!("主板编号: {}", mb_serial));
        let mb_version =
            if !self.motherboard.version.is_empty() && !is_placeholder(&self.motherboard.version) {
                &self.motherboard.version
            } else {
                "N/A"
            };
        let bios_version = if !self.bios.version.is_empty() {
            &self.bios.version
        } else {
            "未知"
        };
        let bios_date = if !self.bios.release_date.is_empty() {
            &self.bios.release_date
        } else {
            "未知"
        };
        lines.push(tr!(
            "主板版本: {}  BIOS版本: {}  更新日期: {}",
            mb_version,
            bios_version,
            bios_date
        ));
        lines.push(tr!(" CPU型号: {}", self.cpu.name));
        let ai_str = if self.cpu.supports_ai {
            " [支持AI人工智能]"
        } else {
            ""
        };
        lines.push(tr!(
            "  核心数: {} 线程数: {}{}",
            self.cpu.cores,
            self.cpu.logical_processors,
            ai_str
        ));
        let total_gb = self.memory.total_physical as f64 / (1024.0 * 1024.0 * 1024.0);
        let available_gb = self.memory.available_physical as f64 / (1024.0 * 1024.0 * 1024.0);
        lines.push(tr!(
            "内存信息: 总大小 {} GB（{} GB 可用） 插槽数: {}",
            format!("{:.0}", total_gb.round()),
            format!("{:.1}", available_gb),
            self.memory.slot_count
        ));
        for (i, stick) in self.memory.sticks.iter().enumerate() {
            let mfr = beautify_memory_manufacturer(&stick.manufacturer);
            let capacity_gb = stick.capacity / (1024 * 1024 * 1024);
            let mem_type = if !stick.memory_type.is_empty() {
                &stick.memory_type
            } else {
                "DDR"
            };
            let part = if !stick.part_number.is_empty() && !is_placeholder(&stick.part_number) {
                &stick.part_number
            } else {
                "Unknown"
            };
            lines.push(format!(
                "          {}: {} {}/{}GB/{} {}",
                i + 1,
                mfr,
                part,
                capacity_gb,
                mem_type,
                stick.speed
            ));
        }
        if !self.gpus.is_empty() {
            lines.push(tr!(
                "显卡信息: 1: {}",
                beautify_gpu_name(&self.gpus[0].name)
            ));
            for (i, gpu) in self.gpus.iter().skip(1).enumerate() {
                lines.push(format!(
                    "          {}: {}",
                    i + 2,
                    beautify_gpu_name(&gpu.name)
                ));
            }
        }
        if !self.network_adapters.is_empty() {
            lines.push(tr!("网卡信息: 1: {}", self.network_adapters[0].description));
            for (i, adapter) in self.network_adapters.iter().skip(1).enumerate() {
                lines.push(format!("          {}: {}", i + 2, adapter.description));
            }
        }
        if let Some(battery) = &self.battery {
            let charging_str = if battery.is_charging {
                "充电中"
            } else if battery.is_ac_connected {
                "未充电"
            } else {
                "放电中"
            };
            lines.push(tr!(
                "电池信息: 当前电量: {}% 充电状态: {}",
                battery.charge_percent,
                charging_str
            ));
            if !battery.model.is_empty() && !is_placeholder(&battery.model) {
                lines.push(tr!("    型号: {}", battery.model));
            }
            if !battery.manufacturer.is_empty() && !is_placeholder(&battery.manufacturer) {
                lines.push(tr!(
                    "  制造商: {} ",
                    beautify_manufacturer_name(&battery.manufacturer)
                ));
            }
            if battery.design_capacity_mwh > 0 {
                lines.push(tr!("设计容量: {} mWh", battery.design_capacity_mwh));
            }
            if battery.full_charge_capacity_mwh > 0 {
                lines.push(tr!("最大容量: {} mWh", battery.full_charge_capacity_mwh));
            }
            if battery.current_capacity_mwh > 0 {
                lines.push(tr!("当前容量: {} mWh", battery.current_capacity_mwh));
            }
        }
        if !self.disks.is_empty() {
            lines.push(tr!(
                "硬盘信息: 1: {}",
                Self::format_disk_info(&self.disks[0])
            ));
            for (i, disk) in self.disks.iter().skip(1).enumerate() {
                lines.push(format!(
                    "          {}: {}",
                    i + 2,
                    Self::format_disk_info(disk)
                ));
            }
        }
        lines.join("\n")
    }

    /// Returns a support-oriented physical/virtual machine classification.
    ///
    /// Manufacturer/model strings are the most widely available signal on the
    /// supported desktop systems. Unknown fingerprints are reported as
    /// inconclusive instead of being asserted to be physical hardware.
    pub fn machine_environment_summary(&self) -> String {
        machine_environment_summary(&self.computer_manufacturer, &self.computer_model)
    }

    fn format_disk_info(disk: &DiskInfo) -> String {
        let size_gb = disk.size as f64 / (1024.0 * 1024.0 * 1024.0);
        let ssd_str = if disk.is_ssd { "固态" } else { "机械" };
        let partition_style = if !disk.partition_style.is_empty() {
            &disk.partition_style
        } else {
            "未知"
        };
        format!(
            "{} [{:.1}GB-{}-{}-{}]",
            disk.model, size_gb, disk.interface_type, partition_style, ssd_str
        )
    }

    fn get_computer_info(info: &mut HardwareInfo) {
        if let Some(name) = read_registry_string(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\ComputerName\ComputerName",
            "ComputerName",
        ) {
            info.computer_name = name;
        }
        if let Some(manufacturer) = read_registry_string(
            HKEY_LOCAL_MACHINE,
            r"HARDWARE\DESCRIPTION\System\BIOS",
            "SystemManufacturer",
        ) {
            info.computer_manufacturer = manufacturer;
        }
        if let Some(model) = read_registry_string(
            HKEY_LOCAL_MACHINE,
            r"HARDWARE\DESCRIPTION\System\BIOS",
            "SystemProductName",
        ) {
            info.computer_model = model;
        }
    }

    fn get_os_info() -> OsInfo {
        let mut os_info = OsInfo::default();
        let nt_path = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        let build_number: u32 = read_registry_string(HKEY_LOCAL_MACHINE, nt_path, "CurrentBuild")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        if let Some(name) = read_registry_string(HKEY_LOCAL_MACHINE, nt_path, "ProductName") {
            if build_number >= 22000 && name.contains("Windows 10") {
                os_info.name = name.replace("Windows 10", "Windows 11");
            } else {
                os_info.name = name;
            }
        } else {
            os_info.name = if build_number >= 22000 {
                "Windows 11".to_string()
            } else if build_number >= 10240 {
                "Windows 10".to_string()
            } else {
                "Windows".to_string()
            };
        }
        if let Some(display_version) =
            read_registry_string(HKEY_LOCAL_MACHINE, nt_path, "DisplayVersion")
        {
            os_info.version = display_version;
        } else if let Some(release_id) =
            read_registry_string(HKEY_LOCAL_MACHINE, nt_path, "ReleaseId")
        {
            os_info.version = release_id;
        }
        if build_number > 0 {
            let ubr = read_registry_dword(HKEY_LOCAL_MACHINE, nt_path, "UBR")
                .map(|u| format!(".{}", u))
                .unwrap_or_default();
            os_info.build_number = format!("{}{}", build_number, ubr);
        }
        unsafe {
            let mut sys_info: SYSTEM_INFO = zeroed();
            GetNativeSystemInfo(&mut sys_info);
            os_info.architecture = match sys_info.Anonymous.Anonymous.wProcessorArchitecture.0 {
                0 => "32 位".to_string(),
                9 => "64 位".to_string(),
                12 => "ARM64".to_string(),
                _ => "未知".to_string(),
            };
        }
        if let Some(product_id) = read_registry_string(HKEY_LOCAL_MACHINE, nt_path, "ProductId") {
            os_info.product_id = product_id;
        }
        if let Some(owner) = read_registry_string(HKEY_LOCAL_MACHINE, nt_path, "RegisteredOwner") {
            os_info.registered_owner = owner;
        }
        if let Some(install_date) = read_registry_dword(HKEY_LOCAL_MACHINE, nt_path, "InstallDate")
        {
            if let Some(dt) = chrono::DateTime::from_timestamp(install_date as i64, 0) {
                os_info.install_date = dt.format("%Y-%m-%d %H:%M:%S").to_string();
            }
        }
        os_info
    }

    fn get_cpu_info() -> CpuInfo {
        let mut cpu_info = CpuInfo::default();
        unsafe {
            let mut sys_info: SYSTEM_INFO = zeroed();
            GetNativeSystemInfo(&mut sys_info);
            cpu_info.logical_processors = sys_info.dwNumberOfProcessors;
            cpu_info.architecture = match sys_info.Anonymous.Anonymous.wProcessorArchitecture.0 {
                0 => "x86".to_string(),
                9 => "x64".to_string(),
                12 => "ARM64".to_string(),
                _ => "未知".to_string(),
            };
        }
        let cpu_path = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
        if let Some(name) =
            read_registry_string(HKEY_LOCAL_MACHINE, cpu_path, "ProcessorNameString")
        {
            cpu_info.name = name.trim().to_string();
            cpu_info.supports_ai = check_cpu_ai_support(&cpu_info.name);
        }
        if let Some(vendor) = read_registry_string(HKEY_LOCAL_MACHINE, cpu_path, "VendorIdentifier")
        {
            cpu_info.manufacturer = vendor;
        }
        if let Some(mhz) = read_registry_dword(HKEY_LOCAL_MACHINE, cpu_path, "~MHz") {
            cpu_info.max_clock_speed = mhz;
            cpu_info.current_clock_speed = mhz;
        }
        cpu_info.cores = get_physical_core_count().unwrap_or(cpu_info.logical_processors);
        cpu_info
    }

    fn get_memory_info() -> MemoryInfo {
        let mut mem_info = MemoryInfo::default();

        // 使用 GlobalMemoryStatusEx 获取内存总量
        unsafe {
            let mut mem_status: MEMORYSTATUSEX = zeroed();
            mem_status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut mem_status).is_ok() {
                mem_info.total_physical = mem_status.ullTotalPhys;
                mem_info.available_physical = mem_status.ullAvailPhys;
                mem_info.total_virtual = mem_status.ullTotalVirtual;
                mem_info.available_virtual = mem_status.ullAvailVirtual;
                mem_info.memory_load = mem_status.dwMemoryLoad;
            }
        }

        // 使用 WMI 获取内存条详细信息
        mem_info.sticks = get_memory_sticks_wmi();
        // Spoofed/corrupt SMBIOS entries show up as 0-byte modules with garbage text.
        mem_info.sticks.retain(|stick| stick.capacity > 0);

        // 使用 WMI 获取内存插槽数
        mem_info.slot_count = get_memory_slot_count_wmi();
        if mem_info.slot_count == 0 && !mem_info.sticks.is_empty() {
            mem_info.slot_count = mem_info.sticks.len() as u32;
        }

        mem_info
    }

    fn get_motherboard_info() -> MotherboardInfo {
        let mut mb_info = MotherboardInfo::default();
        let bios_path = r"HARDWARE\DESCRIPTION\System\BIOS";
        if let Some(manufacturer) =
            read_registry_string(HKEY_LOCAL_MACHINE, bios_path, "BaseBoardManufacturer")
        {
            mb_info.manufacturer = manufacturer;
        }
        if let Some(product) =
            read_registry_string(HKEY_LOCAL_MACHINE, bios_path, "BaseBoardProduct")
        {
            mb_info.product = product;
        }
        if let Some(version) =
            read_registry_string(HKEY_LOCAL_MACHINE, bios_path, "BaseBoardVersion")
        {
            mb_info.version = version;
        }

        // 使用 WMI 获取主板序列号
        if let Some(serial) = get_baseboard_serial_wmi() {
            mb_info.serial_number = serial;
        }

        mb_info
    }

    fn get_bios_info() -> BiosInfo {
        let mut bios_info = BiosInfo::default();
        let bios_path = r"HARDWARE\DESCRIPTION\System\BIOS";
        if let Some(vendor) = read_registry_string(HKEY_LOCAL_MACHINE, bios_path, "BIOSVendor") {
            bios_info.manufacturer = vendor;
        }
        if let Some(version) = read_registry_string(HKEY_LOCAL_MACHINE, bios_path, "BIOSVersion") {
            bios_info.version = version;
        }
        if let Some(date) = read_registry_string(HKEY_LOCAL_MACHINE, bios_path, "BIOSReleaseDate") {
            bios_info.release_date = date;
        }
        if let Some(smbios) =
            read_registry_string(HKEY_LOCAL_MACHINE, bios_path, "SystemBiosVersion")
        {
            bios_info.smbios_version = smbios;
        }
        bios_info
    }

    fn get_disk_info() -> Vec<DiskInfo> {
        let inventory = match crate::core::quick_partition::get_present_physical_disk_inventory() {
            Ok(inventory) => inventory,
            Err(error) => {
                // 没有管理员权限（例如界面演示版）时打不开物理磁盘：退回 WMI（不需要管理员）
                log::warn!("SetupAPI 物理磁盘只读库存失败，改用 WMI: {error}");
                return get_disks_wmi_fallback();
            }
        };
        // WMI is diagnostic-only and is consulted solely if a future provider ever returns a
        // zero-sized snapshot. The current inventory rejects such a snapshot before this point.
        let disk_sizes = get_disk_sizes_wmi();
        inventory
            .into_iter()
            .map(|snapshot| {
                let index = snapshot.disk.disk_number;
                let interface_type = storage_bus_name(snapshot.bus_type);
                let model = snapshot.disk.model.clone();
                let mut size = snapshot.disk.size_bytes;
                if size == 0 {
                    size = disk_sizes.get(&index).copied().unwrap_or(0);
                }
                let partition_style = if snapshot.disk.is_initialized {
                    match snapshot.disk.partition_style {
                        super::disk::PartitionStyle::GPT => "GPT".to_string(),
                        super::disk::PartitionStyle::MBR => "MBR".to_string(),
                        super::disk::PartitionStyle::Unknown => "UNKNOWN".to_string(),
                    }
                } else {
                    "RAW".to_string()
                };
                DiskInfo {
                    model: model.clone(),
                    interface_type: interface_type.clone(),
                    media_type: if snapshot.removable_media {
                        "可移动".to_string()
                    } else {
                        "固定".to_string()
                    },
                    size,
                    serial_number: snapshot.serial_number,
                    firmware_revision: snapshot.firmware_revision,
                    partitions: snapshot.partition_count,
                    partition_style,
                    is_ssd: detect_disk_is_ssd(index, &model, &interface_type),
                    disk_index: index,
                    ..DiskInfo::default()
                }
            })
            .collect()
    }

    fn get_gpu_info() -> Vec<GpuInfo> {
        let mut gpus = Vec::new();
        unsafe {
            let mut device: DISPLAY_DEVICEW = zeroed();
            device.cb = size_of::<DISPLAY_DEVICEW>() as u32;
            let mut index = 0u32;
            while EnumDisplayDevicesW(PCWSTR::null(), index, &mut device, 0) != BOOL(0) {
                const DISPLAY_DEVICE_ACTIVE_FLAG: u32 = 1;
                if (device.StateFlags & DISPLAY_DEVICE_ACTIVE_FLAG) != 0 {
                    let device_string = wchar_to_string(&device.DeviceString);
                    if !device_string.contains("Remote") && !device_string.is_empty() {
                        let mut gpu = GpuInfo {
                            name: device_string.trim().to_string(),
                            ..GpuInfo::default()
                        };
                        if let Some((resolution, refresh)) = get_display_mode(&device.DeviceName) {
                            gpu.current_resolution = resolution;
                            gpu.refresh_rate = refresh;
                        }
                        gpus.push(gpu);
                    }
                }
                index += 1;
                device = zeroed();
                device.cb = size_of::<DISPLAY_DEVICEW>() as u32;
            }
        }
        gpus
    }

    fn get_system_bitlocker_status() -> BitLockerStatus {
        let system_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
        get_bitlocker_status_wmi(&system_drive)
    }

    fn get_system_serial_number() -> String {
        // 首先尝试从注册表获取
        if let Some(serial) = read_registry_string(
            HKEY_LOCAL_MACHINE,
            r"HARDWARE\DESCRIPTION\System\BIOS",
            "SystemSerialNumber",
        ) {
            if !serial.is_empty() && !is_placeholder(&serial) {
                return serial;
            }
        }

        // 使用 WMI 获取 BIOS 序列号
        if let Some(serial) = get_bios_serial_wmi() {
            return serial;
        }

        String::new()
    }

    fn get_device_type() -> DeviceType {
        // 使用 WMI 获取机箱类型
        if let Some(chassis_types) = get_chassis_types_wmi() {
            for chassis_type in chassis_types {
                let device_type = match chassis_type {
                    3 | 4 | 5 | 6 | 7 | 15 | 16 | 35 | 36 => DeviceType::Desktop,
                    8 | 9 | 10 | 11 | 12 | 14 | 18 | 21 | 31 | 32 => DeviceType::Laptop,
                    30 => DeviceType::Tablet,
                    17 | 23 | 28 => DeviceType::Server,
                    _ => DeviceType::Unknown,
                };

                if device_type != DeviceType::Unknown {
                    return device_type;
                }
            }
        }

        // 如果无法通过机箱类型判断，检查是否有电池
        if Self::get_battery_info().is_some() {
            return DeviceType::Laptop;
        }

        DeviceType::Unknown
    }

    fn get_battery_info() -> Option<BatteryInfo> {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetSystemPowerStatus(lpSystemPowerStatus: *mut SYSTEM_POWER_STATUS) -> i32;
        }
        unsafe {
            let mut power_status: SYSTEM_POWER_STATUS = zeroed();
            if GetSystemPowerStatus(&mut power_status) == 0 {
                return None;
            }
            if power_status.BatteryFlag == 128 || power_status.BatteryFlag == 255 {
                return None;
            }

            let mut battery = BatteryInfo {
                charge_percent: if power_status.BatteryLifePercent <= 100 {
                    power_status.BatteryLifePercent
                } else {
                    0
                },
                is_ac_connected: power_status.ACLineStatus == 1,
                is_charging: (power_status.BatteryFlag & 8) != 0,
                ..BatteryInfo::default()
            };

            // 使用 WMI 获取电池详细信息
            let (design_capacity, full_charge_capacity, name) = get_battery_wmi_info();
            if let Some(dc) = design_capacity {
                battery.design_capacity_mwh = dc;
            }
            if let Some(fcc) = full_charge_capacity {
                battery.full_charge_capacity_mwh = fcc;
            }
            if let Some(n) = name {
                battery.model = n;
            }

            // 使用 WMI 获取电池制造商
            if let Some(mfr) = get_portable_battery_manufacturer_wmi() {
                battery.manufacturer = mfr;
            }

            if battery.full_charge_capacity_mwh > 0 && battery.charge_percent > 0 {
                battery.current_capacity_mwh = (battery.full_charge_capacity_mwh as f64
                    * battery.charge_percent as f64
                    / 100.0) as u32;
            }

            Some(battery)
        }
    }
}

/// 已知虚拟机平台的名称；实体机返回 None
fn virtual_machine_provider(manufacturer: &str, model: &str) -> Option<&'static str> {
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
    let provider = virtual_machine_provider(manufacturer, model);
    match provider {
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

fn check_cpu_ai_support(cpu_name: &str) -> bool {
    let name_lower = cpu_name.to_lowercase();
    if name_lower.contains("core ultra") {
        return true;
    }
    if name_lower.contains("ryzen")
        && (name_lower.contains("7940")
            || name_lower.contains("7945")
            || name_lower.contains("7840")
            || name_lower.contains("7640")
            || name_lower.contains("ai"))
    {
        return true;
    }
    if name_lower.contains("snapdragon") && name_lower.contains("x") {
        return true;
    }
    false
}

fn storage_bus_name(bus_type: u32) -> String {
    match bus_type {
        1 => "SCSI".to_string(),
        3 => "ATA".to_string(),
        7 => "USB".to_string(),
        11 => "SATA".to_string(),
        17 => "NVMe".to_string(),
        _ => format!("Unknown({bus_type})"),
    }
}

// ============================================================================
// 硬盘类型检测模块
// 使用多种方法综合判断硬盘是 SSD 还是 HDD
// ============================================================================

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

/// 从 MSFT_PhysicalDisk WMI 类获取的磁盘信息
#[derive(Debug, Clone, Default)]
struct WmiDiskMediaInfo {
    /// DeviceId (对应 PhysicalDrive 编号)
    device_id: String,
    /// 友好名称
    friendly_name: String,
    /// MediaType: 0=Unspecified, 3=HDD, 4=SSD, 5=SCM
    media_type: u16,
    /// BusType: 7=USB, 11=SATA, 17=NVMe 等
    bus_type: u16,
    /// 转速: 0=SSD/闪存, 0xFFFFFFFF=未知HDD, 其他=HDD转速
    spindle_speed: u32,
}

/// 使用 WMI MSFT_PhysicalDisk 类获取所有磁盘的媒体类型信息
/// 这是 Windows 8+ 上最可靠的方法
fn get_wmi_disk_media_info() -> HashMap<u32, WmiDiskMediaInfo> {
    let _com = ComInitGuard::new();
    let mut disk_info_map = HashMap::new();

    // 连接到 Storage 命名空间
    let Some(wmi) = WmiConnection::connect("ROOT\\Microsoft\\Windows\\Storage") else {
        return disk_info_map;
    };

    // 查询 MSFT_PhysicalDisk
    let Some(result) = wmi.query(
        "SELECT DeviceId, FriendlyName, MediaType, BusType, SpindleSpeed FROM MSFT_PhysicalDisk",
    ) else {
        return disk_info_map;
    };

    for obj in result {
        let device_id = obj.get_string("DeviceId").unwrap_or_default();
        let friendly_name = obj.get_string("FriendlyName").unwrap_or_default();
        let media_type = obj.get_u32("MediaType").unwrap_or(0) as u16;
        let bus_type = obj.get_u32("BusType").unwrap_or(0) as u16;
        let spindle_speed = obj.get_u32("SpindleSpeed").unwrap_or(0);

        // DeviceId 通常是数字字符串，如 "0", "1" 等
        if let Ok(disk_index) = device_id.parse::<u32>() {
            disk_info_map.insert(
                disk_index,
                WmiDiskMediaInfo {
                    device_id,
                    friendly_name,
                    media_type,
                    bus_type,
                    spindle_speed,
                },
            );
        }
    }

    disk_info_map
}

/// BusType 常量定义 (来自 MSFT_PhysicalDisk)
mod bus_type {
    pub const UNKNOWN: u16 = 0;
    pub const SCSI: u16 = 1;
    pub const ATAPI: u16 = 2;
    pub const ATA: u16 = 3;
    pub const IEEE1394: u16 = 4; // FireWire
    pub const SSA: u16 = 5;
    pub const FIBRE_CHANNEL: u16 = 6;
    pub const USB: u16 = 7;
    pub const RAID: u16 = 8;
    pub const ISCSI: u16 = 9;
    pub const SAS: u16 = 10;
    pub const SATA: u16 = 11;
    pub const SD: u16 = 12; // Secure Digital
    pub const MMC: u16 = 13; // MultiMedia Card
    pub const VIRTUAL: u16 = 14;
    pub const FILE_BACKED_VIRTUAL: u16 = 15;
    pub const STORAGE_SPACES: u16 = 16;
    pub const NVME: u16 = 17;
    pub const SCM: u16 = 18; // Storage Class Memory
}

/// MediaType 常量定义 (来自 MSFT_PhysicalDisk)
mod media_type {
    pub const UNSPECIFIED: u16 = 0;
    pub const HDD: u16 = 3;
    pub const SSD: u16 = 4;
    pub const SCM: u16 = 5; // Storage Class Memory
}

/// 使用 IOCTL_STORAGE_QUERY_PROPERTY 检测硬盘是否有寻道延迟
/// IncursSeekPenalty = false → SSD
/// IncursSeekPenalty = true → HDD
fn detect_seek_penalty(disk_index: u32) -> Option<bool> {
    // StorageDeviceSeekPenaltyProperty = 7
    const STORAGE_DEVICE_SEEK_PENALTY_PROPERTY: u32 = 7;
    const IOCTL_STORAGE_QUERY_PROPERTY_CODE: u32 = 0x002D1400;

    #[repr(C)]
    #[allow(non_snake_case, dead_code)]
    struct DEVICE_SEEK_PENALTY_DESCRIPTOR {
        Version: u32,
        Size: u32,
        IncursSeekPenalty: u8,
    }

    unsafe {
        let disk_path = format!("\\\\.\\PhysicalDrive{}", disk_index);
        let wide_path: Vec<u16> = disk_path.encode_utf16().chain(std::iter::once(0)).collect();

        let handle = match CreateFileW(
            PCWSTR(wide_path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            HANDLE::default(),
        ) {
            Ok(h) if h != INVALID_HANDLE_VALUE => h,
            _ => return None,
        };

        let mut query: STORAGE_PROPERTY_QUERY = zeroed();
        query.PropertyId = windows::Win32::System::Ioctl::STORAGE_PROPERTY_ID(
            STORAGE_DEVICE_SEEK_PENALTY_PROPERTY as i32,
        );
        query.QueryType = PropertyStandardQuery;

        let mut descriptor: DEVICE_SEEK_PENALTY_DESCRIPTOR = zeroed();
        let mut bytes_returned: u32 = 0;

        let result = DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY_CODE,
            Some(&query as *const _ as *const std::ffi::c_void),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            Some(&mut descriptor as *mut _ as *mut std::ffi::c_void),
            size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>() as u32,
            Some(&mut bytes_returned),
            None,
        );

        let _ = CloseHandle(handle);

        if result.is_ok() && bytes_returned >= size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>() as u32 {
            return Some(descriptor.IncursSeekPenalty != 0);
        }

        None
    }
}

/// 使用 IOCTL 检测硬盘的 Trim 支持
fn detect_trim_support(disk_index: u32) -> Option<bool> {
    const STORAGE_DEVICE_TRIM_PROPERTY: u32 = 8;
    const IOCTL_STORAGE_QUERY_PROPERTY_CODE: u32 = 0x002D1400;

    #[repr(C)]
    #[allow(non_snake_case, dead_code)]
    struct DEVICE_TRIM_DESCRIPTOR {
        Version: u32,
        Size: u32,
        TrimEnabled: u8,
    }

    unsafe {
        let disk_path = format!("\\\\.\\PhysicalDrive{}", disk_index);
        let wide_path: Vec<u16> = disk_path.encode_utf16().chain(std::iter::once(0)).collect();

        let handle = match CreateFileW(
            PCWSTR(wide_path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            HANDLE::default(),
        ) {
            Ok(h) if h != INVALID_HANDLE_VALUE => h,
            _ => return None,
        };

        let mut query: STORAGE_PROPERTY_QUERY = zeroed();
        query.PropertyId =
            windows::Win32::System::Ioctl::STORAGE_PROPERTY_ID(STORAGE_DEVICE_TRIM_PROPERTY as i32);
        query.QueryType = PropertyStandardQuery;

        let mut descriptor: DEVICE_TRIM_DESCRIPTOR = zeroed();
        let mut bytes_returned: u32 = 0;

        let result = DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY_CODE,
            Some(&query as *const _ as *const std::ffi::c_void),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            Some(&mut descriptor as *mut _ as *mut std::ffi::c_void),
            size_of::<DEVICE_TRIM_DESCRIPTOR>() as u32,
            Some(&mut bytes_returned),
            None,
        );

        let _ = CloseHandle(handle);

        if result.is_ok() && bytes_returned >= size_of::<DEVICE_TRIM_DESCRIPTOR>() as u32 {
            return Some(descriptor.TrimEnabled != 0);
        }

        None
    }
}

/// 通过型号名称判断是否为已知的SSD
fn is_known_ssd_by_model(model: &str) -> Option<bool> {
    let model_lower = model.to_lowercase();

    // 1. 明确的SSD关键词 → 一定是SSD
    let ssd_keywords = ["ssd", "nvme", "solid state", "m.2 pcie"];
    for keyword in &ssd_keywords {
        if model_lower.contains(keyword) {
            return Some(true);
        }
    }

    // 2. 明确的HDD关键词/系列 → 一定是HDD
    let hdd_series = [
        // Seagate HDD系列
        "barracuda",
        "ironwolf",
        "skyhawk",
        "exos",
        "firecuda",
        "backup plus",
        "expansion",
        // WD HDD系列
        "wd blue",
        "wd black",
        "wd red",
        "wd purple",
        "wd gold",
        "wd elements",
        "my book",
        "easystore",
        "my passport ultra",
        // Toshiba HDD系列
        "toshiba dt",
        "toshiba hdw",
        "toshiba md",
        "toshiba p300",
        "toshiba x300",
        "toshiba n300",
        "toshiba s300",
        "canvio",
        // Hitachi/HGST
        "hitachi",
        "hgst",
        "ultrastar",
        "deskstar",
        "travelstar",
        // 其他HDD特征
        "hard disk",
        "hdd",
    ];
    for series in &hdd_series {
        if model_lower.contains(series) {
            // 特殊处理：某些系列同时有HDD和SSD版本，需要检查是否有"ssd"后缀
            if !model_lower.contains("ssd") {
                return Some(false);
            }
        }
    }

    // 3. 已知SSD品牌和型号前缀
    let ssd_patterns = [
        // 三星 NVMe/SATA SSD
        "samsung 9",
        "samsung 8",
        "samsung 7",
        "mzvl",
        "mzvp",
        "mzql",
        "pm9",
        "pm981",
        "pm991",
        // 西数 SSD (WD SN系列是NVMe SSD)
        "wd sn",
        "wd_black sn",
        "wd blue sn",
        "wd green sn",
        // Intel SSD
        "intel ssd",
        "intel optane",
        "ssdpe",
        "ssdsc",
        // 海力士/美光
        "hynix",
        "micron",
        "crucial",
        "p1",
        "p2",
        "p3",
        "p5",
        "mx500",
        "bx500",
        // 金士顿 SSD
        "kingston a",
        "kingston nv",
        "kingston kc",
        "kingston snv",
        "kingston sa",
        "sa400",
        "nv1",
        "nv2",
        // 闪迪
        "sandisk",
        "extreme pro",
        "extreme portable",
        "ultra 3d",
        // 其他品牌
        "adata",
        "xpg",
        "plextor",
        "corsair",
        "patriot",
        "pny",
        "transcend",
        "lexar",
        // NVMe型号前缀
        "hfm",
        "pc711",
        "pc801",
        "kxg",
        "thns",
        "kbg",
        // 国产品牌
        "fanxiang",
        "梵想",
        "zhitai",
        "致态",
        "changjiang",
        "长江",
        "gloway",
        "光威",
        "netac",
        "朗科",
        "colorful",
        "七彩虹",
        "aigo",
        "爱国者",
        "hikvision",
        "海康威视",
        "orico ssd",
        "kioxia",
        "铠侠",
        // 移动SSD
        "t5",
        "t7",
        "x5",
        "my passport ssd",
    ];
    for pattern in &ssd_patterns {
        if model_lower.contains(pattern) {
            return Some(true);
        }
    }

    // 4. USB闪存盘品牌/关键词
    let usb_flash_patterns = [
        "datatraveler",
        "cruzer",
        "sandisk ultra",
        "usb flash",
        "flash drive",
        "transcend jetflash",
        "pny attache",
        "lexar jumpdrive",
        "kingston dtig",
        "kingston dtse",
    ];
    for pattern in &usb_flash_patterns {
        if model_lower.contains(pattern) {
            return Some(false);
        } // 不是SSD，也不是HDD
    }

    // 无法通过型号判断
    None
}

/// 通过型号名称判断USB设备是否为外置机械硬盘
fn is_known_usb_hdd(model: &str) -> bool {
    let model_lower = model.to_lowercase();

    // 已知的USB外置机械硬盘品牌/系列
    let usb_hdd_patterns = [
        "wd elements",
        "wd easystore",
        "wd my book",
        "wd my passport ultra",
        "seagate expansion",
        "seagate backup plus",
        "seagate portable",
        "seagate game drive",
        "toshiba canvio",
        "toshiba store",
        "lacie",
        "g-drive",
        "g-technology",
        "transcend storejet",
        "silicon power armor",
    ];

    for pattern in &usb_hdd_patterns {
        if model_lower.contains(pattern) {
            return true;
        }
    }

    false
}

/// 通过型号名称判断USB设备是否为外置SSD
fn is_known_usb_ssd(model: &str) -> bool {
    let model_lower = model.to_lowercase();

    // 已知的USB外置SSD品牌/系列
    let usb_ssd_patterns = [
        "samsung t5",
        "samsung t7",
        "samsung x5",
        "sandisk extreme portable",
        "sandisk extreme pro portable",
        "wd my passport ssd",
        "wd_black p50",
        "wd_black p40",
        "crucial x6",
        "crucial x8",
        "crucial x9",
        "crucial x10",
        "seagate fast ssd",
        "seagate one touch ssd",
        "lacie rugged ssd",
        "lacie portable ssd",
        "nvme portable",
        "usb ssd",
        "portable ssd",
    ];

    for pattern in &usb_ssd_patterns {
        if model_lower.contains(pattern) {
            return true;
        }
    }

    false
}

/// 综合检测磁盘类型
/// 返回 true 表示是 SSD，false 表示是 HDD
fn detect_disk_is_ssd(disk_index: u32, model: &str, interface: &str) -> bool {
    // 获取 WMI 信息（如果可用）
    static WMI_DISK_INFO: std::sync::OnceLock<HashMap<u32, WmiDiskMediaInfo>> =
        std::sync::OnceLock::new();
    let wmi_info = WMI_DISK_INFO.get_or_init(get_wmi_disk_media_info);

    let wmi_disk = wmi_info.get(&disk_index);

    // =====================================================
    // 第1层：接口类型快速判断
    // =====================================================

    // NVMe 接口 → 一定是 SSD
    if interface.to_uppercase() == "NVME" {
        return true;
    }
    if let Some(info) = wmi_disk {
        if info.bus_type == bus_type::NVME {
            return true;
        }
        // SCM (Storage Class Memory) → 类似 SSD
        if info.bus_type == bus_type::SCM {
            return true;
        }
    }

    // =====================================================
    // 第2层：WMI MSFT_PhysicalDisk MediaType（最可靠）
    // =====================================================

    if let Some(info) = wmi_disk {
        match info.media_type {
            media_type::SSD => return true,
            media_type::HDD => return false,
            media_type::SCM => return true,
            media_type::UNSPECIFIED => {
                // MediaType = 0 时需要进一步判断
                // 检查 SpindleSpeed
                if info.spindle_speed > 0 && info.spindle_speed != 0xFFFFFFFF {
                    // 有明确转速 → HDD
                    return false;
                }
                // SpindleSpeed = 0 可能是 SSD 或 USB 闪存盘
                // SpindleSpeed = 0xFFFFFFFF 是未知转速的 HDD
                if info.spindle_speed == 0xFFFFFFFF {
                    // 未知转速，很可能是老式 HDD
                    return false;
                }

                // USB 设备特殊处理
                if info.bus_type == bus_type::USB {
                    // USB 设备需要更精细的判断
                    if is_known_usb_ssd(model) {
                        return true;
                    }
                    if is_known_usb_hdd(model) {
                        return false;
                    }
                    // USB 闪存盘和小型 USB SSD 通常 SpindleSpeed = 0
                    // 无法确定时，默认为非 SSD（避免误判）
                }
            }
            _ => {}
        }
    }

    // =====================================================
    // 第3层：IOCTL 检测
    // =====================================================

    // SeekPenalty 检测（非常可靠）
    if let Some(has_seek_penalty) = detect_seek_penalty(disk_index) {
        // 无寻道延迟 = SSD
        if !has_seek_penalty {
            // 但要排除 USB 闪存盘的误判
            if let Some(info) = wmi_disk {
                if info.bus_type == bus_type::USB && !is_known_usb_ssd(model) {
                    // USB 设备且不是已知的 USB SSD，可能是 U 盘
                    // 继续其他检测
                } else {
                    return true;
                }
            } else {
                return true;
            }
        } else {
            // 有寻道延迟 = HDD
            return false;
        }
    }

    // Trim 支持检测（辅助参考）
    if let Some(has_trim) = detect_trim_support(disk_index) {
        if has_trim {
            // 支持 Trim 通常是 SSD
            // 但某些 HDD 也可能支持，需要结合型号判断
            if let Some(is_ssd) = is_known_ssd_by_model(model) {
                return is_ssd;
            }
            // 如果支持 Trim 且不是已知 HDD，认为是 SSD
            return true;
        }
    }

    // =====================================================
    // 第4层：型号名称匹配（最后手段）
    // =====================================================

    if let Some(is_ssd) = is_known_ssd_by_model(model) {
        return is_ssd;
    }

    // =====================================================
    // 默认判断
    // =====================================================

    // 根据接口类型做最后推断
    match interface.to_uppercase().as_str() {
        "NVME" => true,          // 前面应该已经处理了
        "SCSI" | "SAS" => false, // 服务器磁盘通常是 HDD
        "USB" => {
            // USB 设备默认为非 SSD（保守判断）
            // 因为 USB 闪存盘很常见，误判会困扰用户
            false
        }
        _ => {
            // SATA/ATA 等接口无法确定时，保守判断为 HDD
            false
        }
    }
}

fn read_registry_string(hkey: HKEY, subkey: &str, value_name: &str) -> Option<String> {
    unsafe {
        let subkey_wide: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
        let value_name_wide: Vec<u16> = value_name
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut key_handle: HKEY = HKEY::default();
        if RegOpenKeyExW(
            hkey,
            PCWSTR(subkey_wide.as_ptr()),
            0,
            KEY_READ,
            &mut key_handle,
        )
        .is_err()
        {
            return None;
        }
        let mut buffer: Vec<u8> = vec![0u8; 1024];
        let mut buffer_size = buffer.len() as u32;
        let mut value_type: REG_VALUE_TYPE = REG_VALUE_TYPE(0);
        let result = RegQueryValueExW(
            key_handle,
            PCWSTR(value_name_wide.as_ptr()),
            None,
            Some(&mut value_type),
            Some(buffer.as_mut_ptr()),
            Some(&mut buffer_size),
        );
        let _ = RegCloseKey(key_handle);
        if result.is_err() || value_type.0 != 1 {
            return None;
        }
        let len = (buffer_size as usize) / 2;
        if len > 0 {
            let wide: Vec<u16> = buffer[..len * 2]
                .chunks(2)
                .map(|c| u16::from_le_bytes([c[0], c.get(1).copied().unwrap_or(0)]))
                .collect();
            let s = OsString::from_wide(&wide[..wide.len().saturating_sub(1)]);
            return Some(s.to_string_lossy().to_string());
        }
        None
    }
}

fn read_registry_dword(hkey: HKEY, subkey: &str, value_name: &str) -> Option<u32> {
    unsafe {
        let subkey_wide: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
        let value_name_wide: Vec<u16> = value_name
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut key_handle: HKEY = HKEY::default();
        if RegOpenKeyExW(
            hkey,
            PCWSTR(subkey_wide.as_ptr()),
            0,
            KEY_READ,
            &mut key_handle,
        )
        .is_err()
        {
            return None;
        }
        let mut value: u32 = 0;
        let mut buffer_size = size_of::<u32>() as u32;
        let mut value_type: REG_VALUE_TYPE = REG_VALUE_TYPE(0);
        let result = RegQueryValueExW(
            key_handle,
            PCWSTR(value_name_wide.as_ptr()),
            None,
            Some(&mut value_type),
            Some(&mut value as *mut u32 as *mut u8),
            Some(&mut buffer_size),
        );
        let _ = RegCloseKey(key_handle);
        if result.is_err() || value_type.0 != 4 {
            return None;
        }
        Some(value)
    }
}

fn wchar_to_string(wchars: &[u16]) -> String {
    let len = wchars.iter().position(|&c| c == 0).unwrap_or(wchars.len());
    OsString::from_wide(&wchars[..len])
        .to_string_lossy()
        .to_string()
}

fn get_display_mode(device_name: &[u16]) -> Option<(String, u32)> {
    unsafe {
        let mut devmode: DEVMODEW = zeroed();
        devmode.dmSize = size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(
            PCWSTR(device_name.as_ptr()),
            ENUM_CURRENT_SETTINGS,
            &mut devmode,
        ) != BOOL(0)
        {
            return Some((
                format!("{}x{}", devmode.dmPelsWidth, devmode.dmPelsHeight),
                devmode.dmDisplayFrequency,
            ));
        }
        None
    }
}

/// 主显示器现在的刷新率，以及当前分辨率下最高的刷新率
pub fn primary_refresh_rate() -> Option<(u32, u32)> {
    // 0 和 1 表示“使用默认值”，不是真的刷新率
    let read = |mode| unsafe {
        let mut devmode: DEVMODEW = zeroed();
        devmode.dmSize = size_of::<DEVMODEW>() as u16;
        (EnumDisplaySettingsW(PCWSTR::null(), mode, &mut devmode) != BOOL(0)).then_some(devmode)
    };
    let current = read(ENUM_CURRENT_SETTINGS)?;
    let now = current.dmDisplayFrequency;
    let mut best = now;
    // 显示模式一般几百个；上限只为防止驱动出错时停不下来
    for index in 0..10_000 {
        let Some(mode) = read(ENUM_DISPLAY_SETTINGS_MODE(index)) else {
            break;
        };
        if (mode.dmPelsWidth, mode.dmPelsHeight) == (current.dmPelsWidth, current.dmPelsHeight) {
            best = best.max(mode.dmDisplayFrequency);
        }
    }
    (now > 1).then_some((now, best))
}

fn get_physical_core_count() -> Option<u32> {
    #[repr(C)]
    #[allow(non_snake_case)]
    struct SYSTEM_LOGICAL_PROCESSOR_INFORMATION {
        ProcessorMask: usize,
        Relationship: u32,
        Reserved: [u64; 2],
    }
    const RELATION_PROCESSOR_CORE: u32 = 0;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalProcessorInformation(
            buffer: *mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION,
            return_length: *mut u32,
        ) -> i32;
    }
    unsafe {
        let mut length: u32 = 0;
        let _ = GetLogicalProcessorInformation(std::ptr::null_mut(), &mut length);
        if length == 0 {
            return None;
        }
        let count = length as usize / size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
        let mut buffer: Vec<SYSTEM_LOGICAL_PROCESSOR_INFORMATION> = Vec::with_capacity(count);
        // 先零初始化再 set_len，避免读取未初始化内存（clippy::uninit_vec）
        std::ptr::write_bytes(buffer.as_mut_ptr(), 0, count);
        buffer.set_len(count);
        if GetLogicalProcessorInformation(buffer.as_mut_ptr(), &mut length) == 0 {
            return None;
        }
        let actual_count = length as usize / size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
        let physical_cores = buffer[..actual_count]
            .iter()
            .filter(|info| info.Relationship == RELATION_PROCESSOR_CORE)
            .count() as u32;
        if physical_cores > 0 {
            Some(physical_cores)
        } else {
            None
        }
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;
    if bytes >= TB {
        format!("{:.2} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} Bytes", bytes)
    }
}

#[cfg(test)]
mod diagnostic_tests {
    use super::{
        machine_environment_summary, parse_storage_device_descriptor,
        STORAGE_DEVICE_DESCRIPTOR_HEADER,
    };
    use std::mem::size_of;

    fn write_u32(buffer: &mut [u8], offset: usize, value: u32) {
        buffer[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
    }

    fn storage_descriptor_buffer(declared_size: usize) -> Vec<u8> {
        let mut buffer = vec![0u8; 96];
        write_u32(&mut buffer, 0, 1);
        write_u32(&mut buffer, 4, declared_size as u32);
        buffer[10] = 1;
        write_u32(&mut buffer, 16, 40);
        write_u32(&mut buffer, 20, 52);
        write_u32(&mut buffer, 24, 60);
        write_u32(&mut buffer, 28, 17);
        buffer[40..47].copy_from_slice(b"Model X");
        buffer[47] = 0;
        buffer[52..55].copy_from_slice(b"1.0");
        buffer[55] = 0;
        buffer[60..66].copy_from_slice(b"SERIAL");
        buffer[66] = 0;
        buffer
    }

    #[test]
    fn identifies_common_virtual_machine_vendors() {
        assert!(
            machine_environment_summary("VMware, Inc.", "VMware Virtual Platform")
                .starts_with("虚拟机 (VMware;")
        );
        assert!(
            machine_environment_summary("Microsoft Corporation", "Virtual Machine")
                .starts_with("虚拟机 (Hyper-V;")
        );
        assert!(machine_environment_summary("innotek GmbH", "VirtualBox")
            .starts_with("虚拟机 (VirtualBox;"));
    }

    #[test]
    fn unknown_fingerprint_is_not_asserted_to_be_physical_hardware() {
        let summary = machine_environment_summary("Example Vendor", "Example Model");
        assert!(summary.starts_with("未检测到已知虚拟机特征（可能为实体机；"));
    }

    #[test]
    fn storage_descriptor_requires_complete_fixed_header_and_valid_size() {
        let header_size = size_of::<STORAGE_DEVICE_DESCRIPTOR_HEADER>();
        let buffer = storage_descriptor_buffer(96);
        assert!(parse_storage_device_descriptor(&buffer, (header_size - 1) as u32).is_none());

        let buffer = storage_descriptor_buffer(header_size - 1);
        assert!(parse_storage_device_descriptor(&buffer, buffer.len() as u32).is_none());
    }

    #[test]
    fn storage_descriptor_strings_use_returned_and_declared_bounds() {
        let buffer = storage_descriptor_buffer(96);
        let parsed = parse_storage_device_descriptor(&buffer, 67).unwrap();
        assert_eq!(parsed.model, "Model X");
        assert_eq!(parsed.firmware_revision, "1.0");
        assert_eq!(parsed.serial_number, "SERIAL");
        assert_eq!(parsed.bus_type, 17);
        assert!(parsed.removable_media);

        let parsed = parse_storage_device_descriptor(&buffer, 66).unwrap();
        assert!(parsed.serial_number.is_empty());

        let buffer = storage_descriptor_buffer(66);
        let parsed = parse_storage_device_descriptor(&buffer, buffer.len() as u32).unwrap();
        assert!(parsed.serial_number.is_empty());
    }
}

/// Display names of antivirus products registered with Windows Security Center
/// (`ROOT\\SecurityCenter2`, Vista and later client editions). Used only to name the product in
/// guidance text: Server editions and WinPE have no Security Center, and every failure returns
/// an empty list without affecting any operation.
pub fn registered_antivirus_names() -> Vec<String> {
    let _com = ComInitGuard::new();
    let Some(wmi) = WmiConnection::connect("ROOT\\SecurityCenter2") else {
        return Vec::new();
    };
    let Some(results) = wmi.query("SELECT displayName, productState FROM AntiVirusProduct") else {
        return Vec::new();
    };
    order_antivirus_names(
        results
            .filter_map(|object| {
                let name = object.get_string("displayName")?.trim().to_string();
                let state = object
                    .get_string("productState")
                    .and_then(|value| value.trim().parse::<u32>().ok());
                (!name.is_empty()).then_some((name, state))
            })
            .collect(),
    )
}

/// Security Center keeps listing Microsoft Defender after a third-party product takes over, so
/// third-party products come first and Defender is named only when nothing else is registered.
/// `productState` bit 0x1000 is the widely used "real-time protection on" flag. It is not
/// documented by Microsoft, which is acceptable here because it only orders a hint.
fn order_antivirus_names(products: Vec<(String, Option<u32>)>) -> Vec<String> {
    let mut ranked: Vec<(u8, String)> = Vec::new();
    for (name, state) in products {
        if ranked
            .iter()
            .any(|(_, existing)| existing.eq_ignore_ascii_case(&name))
        {
            continue;
        }
        let enabled = state.is_some_and(|state| state & 0x1000 != 0);
        let defender = name.to_ascii_lowercase().contains("defender");
        let rank = match (defender, enabled) {
            (false, true) => 0,
            (false, false) => 1,
            (true, true) => 2,
            (true, false) => 3,
        };
        ranked.push((rank, name));
    }
    let third_party = ranked.iter().any(|(rank, _)| *rank < 2);
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked
        .into_iter()
        .filter(|(rank, _)| !third_party || *rank < 2)
        .map(|(_, name)| name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antivirus_hint_prefers_third_party_products_over_defender() {
        let names = order_antivirus_names(vec![
            ("Windows Defender".to_string(), Some(0x060100)),
            ("360安全卫士".to_string(), Some(0x060000)),
            ("火绒安全软件".to_string(), Some(0x061000)),
            ("火绒安全软件".to_string(), Some(0x061000)),
        ]);
        assert_eq!(names, vec!["火绒安全软件", "360安全卫士"]);
        assert_eq!(
            order_antivirus_names(vec![("Windows Defender".to_string(), Some(0x061100))]),
            vec!["Windows Defender"]
        );
        assert!(order_antivirus_names(Vec::new()).is_empty());
    }
}
