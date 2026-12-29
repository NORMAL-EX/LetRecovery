//! Read-only system, memory, display, registry and power probes.

use super::*;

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

impl HardwareInfo {
    pub(super) fn get_computer_info(info: &mut HardwareInfo) {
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

    pub(super) fn get_os_info() -> OsInfo {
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

    pub(super) fn get_cpu_info() -> CpuInfo {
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

    pub(super) fn get_memory_info() -> MemoryInfo {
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

    pub(super) fn get_motherboard_info() -> MotherboardInfo {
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

    pub(super) fn get_bios_info() -> BiosInfo {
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

    pub(super) fn get_gpu_info() -> Vec<GpuInfo> {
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

    pub(super) fn get_system_bitlocker_status() -> BitLockerStatus {
        let system_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
        get_bitlocker_status_wmi(&system_drive)
    }

    pub(super) fn get_system_serial_number() -> String {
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

    pub(super) fn get_device_type() -> DeviceType {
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

    pub(super) fn get_battery_info() -> Option<BatteryInfo> {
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

pub(super) fn read_registry_dword(hkey: HKEY, subkey: &str, value_name: &str) -> Option<u32> {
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
