//! Hardware observations, display hints and descriptor bounds.

use super::*;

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
