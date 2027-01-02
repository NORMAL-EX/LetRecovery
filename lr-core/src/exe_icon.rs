// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 取程序文件（exe、dll）里的图标：直接读文件里的资源，不加载程序，也不经过 GDI。
//!
//! 已安装的软件在注册表里登记的图标（`DisplayIcon`）多半就是它的主程序。
use std::cmp::Reverse;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// 图标文件最多多大
const MAX_BYTES: u32 = 400 * 1024;
/// 要画成 36 DIP、最大 250% 缩放：这么宽就够清楚，再大只是多占内存
const WANTED: u32 = 96;
const RT_ICON: u32 = 3;
const RT_GROUP_ICON: u32 = 14;
/// 资源目录里的偏移带这一位时，指向下一层目录
const SUBDIRECTORY: u32 = 0x8000_0000;
/// 一层最多看多少项，防止损坏的文件
const MAX_ENTRIES: usize = 4096;

type ReadAt<'a> = dyn FnMut(u64, usize) -> Option<Vec<u8>> + 'a;

/// 取出图标，返回 ICO 文件的内容。`index` 是 `DisplayIcon` 逗号后面的数：第几个图标，负数时是资源编号
pub fn extract(path: &Path, index: i32) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let mut read = |offset: u64, size: usize| -> Option<Vec<u8>> {
        if offset.checked_add(size as u64)? > length {
            return None;
        }
        let mut bytes = vec![0; size];
        file.seek(SeekFrom::Start(offset)).ok()?;
        file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    };
    // 直接登记了图标文件的
    if read(0, 4)? == [0, 0, 1, 0] {
        return (length <= u64::from(MAX_BYTES)).then(|| read(0, length as usize))?;
    }
    from_program(&mut read, index)
}

fn from_program(read: &mut ReadAt, index: i32) -> Option<Vec<u8>> {
    let dos = read(0, 64)?;
    if !dos.starts_with(b"MZ") {
        return None;
    }
    let start = u64::from(u32_at(&dos, 0x3C)?);
    let head = read(start, 24)?;
    if !head.starts_with(b"PE\0\0") {
        return None;
    }
    let sections = usize::from(u16_at(&head, 6)?).min(96);
    let optional = usize::from(u16_at(&head, 20)?);
    let header = read(start + 24, optional)?;
    // 数据目录的第 3 项是资源；64 位程序前面的字段长 16 字节
    let directories = if u16_at(&header, 0)? == 0x20B {
        112
    } else {
        96
    };
    let resources = u32_at(&header, directories + 16)?;
    let table = read(start + 24 + optional as u64, sections * 40)?;
    // 内存里的位置 → 文件里的位置
    let place = |address: u32| {
        table.chunks_exact(40).find_map(|section| {
            let size = u32_at(section, 8)?.max(u32_at(section, 16)?);
            let inside = address.checked_sub(u32_at(section, 12)?)?;
            (inside < size).then_some(u64::from(u32_at(section, 20)?) + u64::from(inside))
        })
    };
    let base = place(resources)?;
    let types = entries(read, base, 0)?;
    let kind = |wanted: u32| {
        types
            .iter()
            .find(|(id, _)| *id == wanted)
            .map(|(_, at)| *at & !SUBDIRECTORY)
    };
    let groups = entries(read, base, kind(RT_GROUP_ICON)?)?;
    let chosen = if index < 0 {
        groups.iter().find(|(id, _)| *id == index.unsigned_abs())
    } else {
        groups.get(index as usize)
    };
    let (_, at) = *chosen.or(groups.first())?;
    let group = data(read, base, &place, at)?;
    // 一组里是同一个图标的几种大小，每项 14 字节
    let count = usize::from(u16_at(&group, 4)?);
    let best = group
        .get(6..)?
        .chunks_exact(14)
        .take(count)
        .filter(|item| u32_at(item, 8).is_some_and(|size| size <= MAX_BYTES))
        .min_by_key(|item| {
            // 0 表示 256
            let width = match item[0] {
                0 => 256,
                width => u32::from(width),
            };
            let bits = u16_at(item, 6).unwrap_or(0);
            // 先要够大的里面最小的，都不够大时要最大的；颜色多的优先
            let far = if width >= WANTED {
                width - WANTED
            } else {
                1000 - width
            };
            (far, Reverse(bits))
        })?;
    let id = u32::from(u16_at(best, 12)?);
    let icons = entries(read, base, kind(RT_ICON)?)?;
    let (_, at) = *icons.iter().find(|(number, _)| *number == id)?;
    let picture = data(read, base, &place, at)?;
    // ICO 文件：6 字节头、一项 16 字节，后面就是图
    let mut out = vec![0, 0, 1, 0, 1, 0];
    out.extend_from_slice(&best[..8]);
    out.extend_from_slice(&(picture.len() as u32).to_le_bytes());
    out.extend_from_slice(&22_u32.to_le_bytes());
    out.extend_from_slice(&picture);
    Some(out)
}

/// 资源目录的一层：(编号, 下一层或数据在哪里)
fn entries(read: &mut ReadAt, base: u64, offset: u32) -> Option<Vec<(u32, u32)>> {
    let at = base + u64::from(offset);
    let head = read(at, 16)?;
    let count = usize::from(u16_at(&head, 12)?) + usize::from(u16_at(&head, 14)?);
    let list = read(at + 16, count.min(MAX_ENTRIES) * 8)?;
    list.chunks_exact(8)
        .map(|item| Some((u32_at(item, 0)?, u32_at(item, 4)?)))
        .collect()
}

/// 一项资源的内容。编号下面还有一层语言，取第一种
fn data(
    read: &mut ReadAt,
    base: u64,
    place: &dyn Fn(u32) -> Option<u64>,
    at: u32,
) -> Option<Vec<u8>> {
    let leaf = if at & SUBDIRECTORY != 0 {
        entries(read, base, at & !SUBDIRECTORY)?.first()?.1
    } else {
        at
    };
    let entry = read(base + u64::from(leaf), 16)?;
    let (address, size) = (u32_at(&entry, 0)?, u32_at(&entry, 4)?);
    if size == 0 || size > MAX_BYTES {
        return None;
    }
    read(place(address)?, size as usize)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: u32 = 0x1000;
    const RAW: u32 = 0x200;

    /// 只有资源的最小 PE：一组图标，里面是给出的几种宽度；每张图的内容是它的宽度
    fn program(widths: &[u8]) -> Vec<u8> {
        let mut rsrc = Vec::new();
        let dir = |items: &[(u32, u32)]| {
            let mut out = vec![0; 14];
            out.extend_from_slice(&(items.len() as u16).to_le_bytes());
            for (id, at) in items {
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(&at.to_le_bytes());
            }
            out
        };
        let n = widths.len() as u32;
        // 布局：根、图标目录、组目录、各叶子、数据
        let icons_at = 16 + 2 * 8;
        let groups_at = icons_at + 16 + n * 8;
        let leaves_at = groups_at + 16 + 8;
        let group_leaf = leaves_at + n * 16;
        let data_at = group_leaf + 16;
        rsrc.extend(dir(&[
            (RT_ICON, icons_at | SUBDIRECTORY),
            (RT_GROUP_ICON, groups_at | SUBDIRECTORY),
        ]));
        let icons: Vec<(u32, u32)> = (0..n).map(|i| (i + 1, leaves_at + i * 16)).collect();
        rsrc.extend(dir(&icons));
        rsrc.extend(dir(&[(7, group_leaf)]));
        let leaf = |at: u32, size: u32| {
            let mut out = (BASE + at).to_le_bytes().to_vec();
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&[0; 8]);
            out
        };
        for i in 0..n {
            rsrc.extend(leaf(data_at + i, 1));
        }
        rsrc.extend(leaf(data_at + n, 6 + n * 14));
        rsrc.extend_from_slice(widths);
        rsrc.extend_from_slice(&[0, 0, 1, 0]);
        rsrc.extend_from_slice(&(n as u16).to_le_bytes());
        for (i, width) in widths.iter().enumerate() {
            rsrc.extend_from_slice(&[*width, *width, 0, 0, 1, 0, 32, 0, 1, 0, 0, 0]);
            rsrc.extend_from_slice(&(i as u16 + 1).to_le_bytes());
        }
        let mut file = vec![0; RAW as usize];
        file[..2].copy_from_slice(b"MZ");
        file[0x3C] = 0x40;
        file[0x40..0x44].copy_from_slice(b"PE\0\0");
        file[0x46] = 1;
        file[0x58..0x5A].copy_from_slice(&0x20B_u16.to_le_bytes());
        // 64 位：数据目录从 112 开始，第 3 项是资源
        let resources = 0x58 + 112 + 16;
        // 可选头要放得下它
        file[0x54..0x56].copy_from_slice(&136_u16.to_le_bytes());
        file[resources..resources + 4].copy_from_slice(&BASE.to_le_bytes());
        let section = 0x58 + 136;
        for (at, value) in [(8, 0x1000), (12, BASE), (16, 0x1000), (20, RAW)] {
            file[section + at..section + at + 4].copy_from_slice(&value.to_le_bytes());
        }
        file.extend(rsrc);
        file
    }

    fn pick(bytes: &[u8], index: i32) -> Option<Vec<u8>> {
        let mut read = |offset: u64, size: usize| -> Option<Vec<u8>> {
            let start = usize::try_from(offset).ok()?;
            bytes.get(start..start + size).map(<[u8]>::to_vec)
        };
        from_program(&mut read, index)
    }

    #[test]
    fn the_right_size_is_taken_from_the_resources() {
        // 最后一个字节是图的内容：它的宽度
        let last = |widths: &[u8]| *pick(&program(widths), 0).unwrap().last().unwrap();
        assert_eq!(last(&[16, 32, 48, 128, 0]), 128);
        assert_eq!(last(&[16, 48, 32]), 48);
        assert_eq!(last(&[16, 0]), 0);
        let icon = pick(&program(&[48]), 0).unwrap();
        assert_eq!(icon[..6], [0, 0, 1, 0, 1, 0]);
        assert_eq!(icon.len(), 23);
        // 资源编号、超出范围的序号都找得到
        assert!(pick(&program(&[48]), -7).is_some() && pick(&program(&[48]), 9).is_some());
    }

    #[test]
    fn damaged_files_give_nothing() {
        assert_eq!(pick(b"", 0), None);
        assert_eq!(pick(&[0; 4096], 0), None);
        let whole = program(&[48]);
        for length in (0..whole.len()).step_by(7) {
            let _ = pick(&whole[..length], 0);
        }
    }
}
