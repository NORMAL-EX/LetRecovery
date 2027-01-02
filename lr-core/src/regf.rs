// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从注册表配置单元文件（`SYSTEM` 之类）里读一个文字值。
//!
//! 只读、不加载：不需要管理员权限，也不会往文件里写东西。用来看 PE 镜像里的启动命令。
//! 格式见 <https://github.com/msuhanov/regf/blob/master/Windows%20registry%20file%20format%20specification.md>。

/// 各个单元的位置从这里开始算
const BINS: usize = 0x1000;
/// 名称用单字节（Latin-1）存放
const KEY_NAME_IS_BYTES: u16 = 0x20;
const VALUE_NAME_IS_BYTES: u16 = 0x01;
/// 数据不超过 4 字节时直接放在“位置”字段里
const DATA_IS_INLINE: u32 = 0x8000_0000;
/// 比这更长的数据要分段存放，启动命令用不到
const MAX_DATA: usize = 16_344;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let part = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([part[0], part[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let part = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([part[0], part[1], part[2], part[3]]))
}

/// 一个单元的内容（不含开头表示长度的 4 字节）
fn cell(hive: &[u8], offset: u32) -> Option<&[u8]> {
    let start = BINS.checked_add(offset as usize)?;
    // 使用中的单元，长度是负数
    let size = (u32_at(hive, start)? as i32).unsigned_abs() as usize;
    hive.get(start + 4..start.checked_add(size)?)
}

fn name(bytes: &[u8], single_byte: bool) -> String {
    if single_byte {
        bytes.iter().map(|byte| char::from(*byte)).collect()
    } else {
        wide(bytes)
    }
}

fn wide(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

fn key_name(key: &[u8]) -> Option<String> {
    let length = usize::from(u16_at(key, 0x48)?);
    let single_byte = u16_at(key, 2)? & KEY_NAME_IS_BYTES != 0;
    Some(name(key.get(0x4C..0x4C + length)?, single_byte))
}

/// 下级项的位置。项很多时，列表本身还会分成几份（`ri`）
fn subkeys(hive: &[u8], list: u32, depth: usize) -> Vec<u32> {
    let mut found = Vec::new();
    let Some(list) = cell(hive, list).filter(|_| depth < 4) else {
        return found;
    };
    let (Some(kind), Some(count)) = (list.get(..2), u16_at(list, 2)) else {
        return found;
    };
    let step = match kind {
        b"lf" | b"lh" => 8,
        b"li" | b"ri" => 4,
        _ => return found,
    };
    for index in 0..usize::from(count) {
        let Some(offset) = u32_at(list, 4 + index * step) else {
            break;
        };
        if kind == b"ri" {
            found.extend(subkeys(hive, offset, depth + 1));
        } else {
            found.push(offset);
        }
    }
    found
}

/// `hive` 是整个文件，`path` 是从根开始的各级项名，如 `["Setup"]`。没有这个值或不是文字时返回 None
pub fn read_string(hive: &[u8], path: &[&str], value: &str) -> Option<String> {
    if !hive.starts_with(b"regf") {
        return None;
    }
    let mut key = cell(hive, u32_at(hive, 0x24)?)?;
    for wanted in path {
        key = subkeys(hive, u32_at(key, 0x1C)?, 0)
            .into_iter()
            .filter_map(|offset| cell(hive, offset))
            .filter(|key| key.starts_with(b"nk"))
            .find(|key| key_name(key).is_some_and(|name| name.eq_ignore_ascii_case(wanted)))?;
    }
    let count = u32_at(key, 0x24)? as usize;
    let list = cell(hive, u32_at(key, 0x28)?)?;
    (0..count)
        .map_while(|index| u32_at(list, index * 4))
        .filter_map(|offset| cell(hive, offset))
        .filter(|item| item.starts_with(b"vk"))
        .find(|item| value_name(item).is_some_and(|name| name.eq_ignore_ascii_case(value)))
        .and_then(|item| value_text(hive, item))
}

fn value_name(item: &[u8]) -> Option<String> {
    let length = usize::from(u16_at(item, 2)?);
    let single_byte = u16_at(item, 0x10)? & VALUE_NAME_IS_BYTES != 0;
    Some(name(item.get(0x14..0x14 + length)?, single_byte))
}

fn value_text(hive: &[u8], item: &[u8]) -> Option<String> {
    if !matches!(u32_at(item, 0x0C)?, REG_SZ | REG_EXPAND_SZ) {
        return None;
    }
    let size = u32_at(item, 4)?;
    let data = if size & DATA_IS_INLINE != 0 {
        item.get(8..8 + ((size & !DATA_IS_INLINE) as usize).min(4))?
    } else {
        let size = size as usize;
        cell(hive, u32_at(item, 8)?)
            .filter(|_| size <= MAX_DATA)?
            .get(..size)?
    };
    Some(wide(data).trim_end_matches('\0').to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 拼一个最小的配置单元：根 → Setup → 几个值
    struct Builder(Vec<u8>);

    impl Builder {
        fn cell(&mut self, data: &[u8]) -> u32 {
            let offset = self.0.len() as u32;
            let size = (data.len() + 4).next_multiple_of(8);
            self.0.extend_from_slice(&(-(size as i32)).to_le_bytes());
            self.0.extend_from_slice(data);
            self.0.resize(offset as usize + size, 0);
            offset
        }

        fn key(&mut self, name: &str, subkeys: Option<u32>, values: Option<(u32, u32)>) -> u32 {
            let mut data = vec![0; 0x4C];
            data[..2].copy_from_slice(b"nk");
            data[2..4].copy_from_slice(&KEY_NAME_IS_BYTES.to_le_bytes());
            data[0x1C..0x20].copy_from_slice(&subkeys.unwrap_or(u32::MAX).to_le_bytes());
            let (count, list) = values.unwrap_or((0, u32::MAX));
            data[0x24..0x28].copy_from_slice(&count.to_le_bytes());
            data[0x28..0x2C].copy_from_slice(&list.to_le_bytes());
            data[0x48..0x4A].copy_from_slice(&(name.len() as u16).to_le_bytes());
            data.extend_from_slice(name.as_bytes());
            self.cell(&data)
        }

        fn value(&mut self, name: &str, kind: u32, data: &[u8]) -> u32 {
            let place = self.cell(data);
            let mut item = b"vk".to_vec();
            item.extend_from_slice(&(name.len() as u16).to_le_bytes());
            item.extend_from_slice(&(data.len() as u32).to_le_bytes());
            item.extend_from_slice(&place.to_le_bytes());
            item.extend_from_slice(&kind.to_le_bytes());
            item.extend_from_slice(&VALUE_NAME_IS_BYTES.to_le_bytes());
            item.extend_from_slice(&[0; 2]);
            item.extend_from_slice(name.as_bytes());
            self.cell(&item)
        }

        fn list(&mut self, kind: &[u8; 2], offsets: &[u32]) -> u32 {
            let mut data = kind.to_vec();
            data.extend_from_slice(&(offsets.len() as u16).to_le_bytes());
            for offset in offsets {
                data.extend_from_slice(&offset.to_le_bytes());
                if kind == b"lh" || kind == b"lf" {
                    data.extend_from_slice(&[0; 4]);
                }
            }
            self.cell(&data)
        }
    }

    #[test]
    fn the_startup_command_is_read_without_loading_the_hive() {
        let command = r"pecmd.exe main %Windows%\System32\pecmd.ini";
        let text: Vec<u8> = format!("{command}\0")
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let mut builder = Builder(vec![0; 0x20]);
        let other = builder.value("SetupType", 4, &2_u32.to_le_bytes());
        let value = builder.value("CmdLine", REG_SZ, &text);
        let mut values = Vec::new();
        for offset in [other, value] {
            values.extend_from_slice(&offset.to_le_bytes());
        }
        let values = builder.cell(&values);
        let setup = builder.key("Setup", None, Some((2, values)));
        let select = builder.key("Select", None, None);
        let first = builder.list(b"lh", &[select]);
        let second = builder.list(b"li", &[setup]);
        let both = builder.list(b"ri", &[first, second]);
        let root = builder.key("ROOT", Some(both), None);
        let mut hive = vec![0; BINS];
        hive[..4].copy_from_slice(b"regf");
        hive[0x24..0x28].copy_from_slice(&root.to_le_bytes());
        hive.extend_from_slice(&builder.0);

        assert_eq!(
            read_string(&hive, &["setup"], "cmdline").as_deref(),
            Some(command)
        );
        assert_eq!(read_string(&hive, &["Setup"], "SetupType"), None);
        assert_eq!(read_string(&hive, &["Select"], "CmdLine"), None);
        assert_eq!(read_string(&hive, &["Missing"], "CmdLine"), None);
        // 截断、损坏的文件不能让程序崩溃
        for length in [0, 3, 0x30, BINS + 8, hive.len() / 2] {
            assert_eq!(read_string(&hive[..length], &["Setup"], "CmdLine"), None);
        }
    }
}
