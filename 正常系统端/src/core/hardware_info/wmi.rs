//! COM lifetime, WMI conversions and optional inventory queries.

use super::*;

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
pub(super) fn get_variant_vt(var: &VARIANT) -> VARENUM {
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

/// 使用 WMI 获取内存条信息
pub(super) fn get_memory_sticks_wmi() -> Vec<MemoryStickInfo> {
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
pub(super) fn get_memory_slot_count_wmi() -> u32 {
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
pub(super) fn get_baseboard_serial_wmi() -> Option<String> {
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
pub(super) fn get_bios_serial_wmi() -> Option<String> {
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
pub(super) fn get_chassis_types_wmi() -> Option<Vec<u16>> {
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
pub(super) fn get_battery_wmi_info() -> (Option<u32>, Option<u32>, Option<String>) {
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
pub(super) fn get_portable_battery_manufacturer_wmi() -> Option<String> {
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

/// 使用 WMI 获取磁盘大小信息
pub(super) fn get_disk_sizes_wmi() -> HashMap<u32, u64> {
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
pub(super) fn get_bitlocker_status_wmi(drive_letter: &str) -> BitLockerStatus {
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
pub(super) fn get_bitlocker_status_registry(drive_letter: &str) -> BitLockerStatus {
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

/// 从 MSFT_PhysicalDisk WMI 类获取的磁盘信息
#[derive(Debug, Clone, Default)]
pub(super) struct WmiDiskMediaInfo {
    /// DeviceId (对应 PhysicalDrive 编号)
    device_id: String,
    /// 友好名称
    friendly_name: String,
    /// MediaType: 0=Unspecified, 3=HDD, 4=SSD, 5=SCM
    pub(super) media_type: u16,
    /// BusType: 7=USB, 11=SATA, 17=NVMe 等
    pub(super) bus_type: u16,
    /// 转速: 0=SSD/闪存, 0xFFFFFFFF=未知HDD, 其他=HDD转速
    pub(super) spindle_speed: u32,
}

/// 使用 WMI MSFT_PhysicalDisk 类获取所有磁盘的媒体类型信息
/// 这是 Windows 8+ 上最可靠的方法
pub(super) fn get_wmi_disk_media_info() -> HashMap<u32, WmiDiskMediaInfo> {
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
pub(super) fn order_antivirus_names(products: Vec<(String, Option<u32>)>) -> Vec<String> {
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
