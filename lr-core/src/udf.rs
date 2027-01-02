// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 在 UDF 光盘镜像里找一个文件的位置。
//!
//! 微软发布的 Windows 安装镜像用 UDF 存放文件，ISO 9660 部分只有一个说明文件。要快速判断镜像里有没有
//! `sources\install.wim`，不必挂载：读几个扇区就能定位。只实现查找需要的部分（ECMA-167 / UDF 1.02–2.01，
//! 一个普通分区），不支持的结构返回错误，由调用方按“不能确定”处理。
use std::io::{Error, ErrorKind, Result};

const SECTOR: u64 = 2048;
/// 一个目录最多读这么多
const MAX_DIRECTORY: u64 = 16 << 20;
const MAX_EXTENTS: usize = 4096;

/// 读 `长度` 字节，从 `偏移` 开始；读不够算错误
pub type ReadAt<'a> = &'a mut dyn FnMut(u64, usize) -> Result<Vec<u8>>;

/// 镜像里的一个文件：各段在镜像里的 (偏移, 长度)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UdfFile {
    pub length: u64,
    pub extents: Vec<(u64, u64)>,
}

struct Node {
    directory: bool,
    length: u64,
    data: Data,
}

enum Data {
    /// 小文件直接放在描述符里
    Embedded(Vec<u8>),
    Extents(Vec<(u64, u64)>),
}

fn bad(message: &str) -> Error {
    Error::new(ErrorKind::InvalidData, message.to_owned())
}
fn u16_at(bytes: &[u8], at: usize) -> Result<u16> {
    let raw = bytes.get(at..at + 2).ok_or_else(|| bad("UDF 结构不完整"))?;
    Ok(u16::from_le_bytes([raw[0], raw[1]]))
}
fn u32_at(bytes: &[u8], at: usize) -> Result<u32> {
    let raw = bytes.get(at..at + 4).ok_or_else(|| bad("UDF 结构不完整"))?;
    Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
}
fn u64_at(bytes: &[u8], at: usize) -> Result<u64> {
    Ok(u64::from(u32_at(bytes, at)?) | u64::from(u32_at(bytes, at + 4)?) << 32)
}

/// 描述符开头的标签：校验和不对说明不是 UDF 结构
fn tag(bytes: &[u8]) -> Result<u16> {
    let head = bytes.get(..16).ok_or_else(|| bad("UDF 结构不完整"))?;
    let sum = head
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != 4)
        .fold(0_u8, |sum, (_, byte)| sum.wrapping_add(*byte));
    if sum != head[4] {
        return Err(bad("UDF 描述符校验不对"));
    }
    u16_at(head, 0)
}

struct Volume {
    /// 分区从第几个扇区开始
    start: u64,
    /// 根目录文件描述符在分区里的块号
    root: u32,
}

impl Volume {
    fn offset(&self, block: u32) -> u64 {
        (self.start + u64::from(block)) * SECTOR
    }

    fn open(read: ReadAt) -> Result<Volume> {
        const ANCHOR: u16 = 2;
        const PARTITION: u16 = 5;
        const LOGICAL_VOLUME: u16 = 6;
        const TERMINATOR: u16 = 8;
        const FILE_SET: u16 = 256;
        let anchor = read(256 * SECTOR, SECTOR as usize)?;
        if tag(&anchor)? != ANCHOR {
            return Err(bad("不是 UDF 镜像"));
        }
        let sectors = u64::from(u32_at(&anchor, 16)?) / SECTOR;
        let first = u64::from(u32_at(&anchor, 20)?);
        let mut start = None;
        let mut file_set = None;
        for sector in first..first + sectors.min(64) {
            let descriptor = read(sector * SECTOR, SECTOR as usize)?;
            match tag(&descriptor) {
                Ok(PARTITION) => start = Some(u64::from(u32_at(&descriptor, 188)?)),
                Ok(LOGICAL_VOLUME) => {
                    if u64::from(u32_at(&descriptor, 212)?) != SECTOR {
                        return Err(bad("不支持的 UDF 块大小"));
                    }
                    // 第一个分区映射必须是普通分区（类型 1），不支持虚拟分区和元数据分区
                    if descriptor.get(440) != Some(&1) {
                        return Err(bad("不支持的 UDF 分区类型"));
                    }
                    file_set = Some(u32_at(&descriptor, 248 + 4)?);
                }
                Ok(TERMINATOR) => break,
                _ => {}
            }
        }
        let (Some(start), Some(file_set)) = (start, file_set) else {
            return Err(bad("UDF 卷描述符不全"));
        };
        let mut volume = Volume { start, root: 0 };
        let descriptor = read(volume.offset(file_set), SECTOR as usize)?;
        if tag(&descriptor)? != FILE_SET {
            return Err(bad("找不到 UDF 文件集"));
        }
        volume.root = u32_at(&descriptor, 400 + 4)?;
        Ok(volume)
    }

    fn node(&self, block: u32, read: ReadAt) -> Result<Node> {
        const FILE_ENTRY: u16 = 261;
        const EXTENDED_FILE_ENTRY: u16 = 266;
        const DIRECTORY: u8 = 4;
        let bytes = read(self.offset(block), SECTOR as usize)?;
        let (attributes, allocation, body) = match tag(&bytes)? {
            FILE_ENTRY => (u32_at(&bytes, 168)?, u32_at(&bytes, 172)?, 176),
            EXTENDED_FILE_ENTRY => (u32_at(&bytes, 208)?, u32_at(&bytes, 212)?, 216),
            _ => return Err(bad("不是 UDF 文件描述符")),
        };
        let length = u64_at(&bytes, 56)?;
        let from = body + attributes as usize;
        let table = bytes
            .get(from..from + allocation as usize)
            .ok_or_else(|| bad("UDF 分配表超出范围"))?;
        // 低 3 位：分配描述符的种类
        let data = match u16_at(&bytes, 34)? & 7 {
            0 => Data::Extents(self.extents(table, 8, length)?),
            1 => Data::Extents(self.extents(table, 16, length)?),
            3 => Data::Embedded(table.to_vec()),
            _ => return Err(bad("不支持的 UDF 分配方式")),
        };
        Ok(Node {
            directory: bytes.get(27) == Some(&DIRECTORY),
            length,
            data,
        })
    }

    /// short_ad（8 字节）与 long_ad（16 字节）的前 8 字节相同：长度、块号
    fn extents(&self, table: &[u8], step: usize, length: u64) -> Result<Vec<(u64, u64)>> {
        let mut out = Vec::new();
        let mut left = length;
        for entry in table.chunks_exact(step) {
            let raw = u32_at(entry, 0)?;
            let (kind, size) = (raw >> 30, u64::from(raw & 0x3FFF_FFFF));
            if size == 0 || left == 0 {
                break;
            }
            // 0 = 已写入；其他是没有内容的空洞，或者分配表接在别处
            if kind != 0 || out.len() >= MAX_EXTENTS {
                return Err(bad("不支持的 UDF 分配方式"));
            }
            out.push((self.offset(u32_at(entry, 4)?), size.min(left)));
            left -= size.min(left);
        }
        if left > 0 {
            return Err(bad("UDF 分配表不完整"));
        }
        Ok(out)
    }

    fn find(&self, directory: &Node, wanted: &str, read: ReadAt) -> Result<Option<u32>> {
        const IDENTIFIER: u16 = 257;
        const DELETED: u8 = 0x04;
        const PARENT: u8 = 0x08;
        if directory.length > MAX_DIRECTORY {
            return Err(bad("UDF 目录过大"));
        }
        let bytes = match &directory.data {
            Data::Embedded(bytes) => bytes.clone(),
            Data::Extents(extents) => {
                let mut bytes = Vec::new();
                for (offset, size) in extents {
                    bytes.extend(read(*offset, *size as usize)?);
                }
                bytes
            }
        };
        let mut at = 0;
        while at + 38 <= bytes.len() {
            let entry = &bytes[at..];
            if tag(entry)? != IDENTIFIER {
                return Err(bad("UDF 目录已损坏"));
            }
            let flags = entry[18];
            let name_length = usize::from(entry[19]);
            let skipped = usize::from(u16_at(entry, 36)?);
            let name = entry
                .get(38 + skipped..38 + skipped + name_length)
                .ok_or_else(|| bad("UDF 目录已损坏"))?;
            if flags & (DELETED | PARENT) == 0 && decode_name(name).eq_ignore_ascii_case(wanted) {
                return Ok(Some(u32_at(entry, 20 + 4)?));
            }
            at += (38 + skipped + name_length).div_ceil(4) * 4;
        }
        Ok(None)
    }
}

/// OSTA CS0：第一个字节是每个字符的位数
fn decode_name(raw: &[u8]) -> String {
    match raw.split_first() {
        Some((8, rest)) => rest.iter().map(|byte| char::from(*byte)).collect(),
        Some((16, rest)) => {
            let units: Vec<u16> = rest
                .chunks_exact(2)
                .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::new(),
    }
}

/// 找一个文件，`path` 是各级名称（忽略大小写）。不是 UDF 或结构不支持时返回错误，没有这个文件时返回 None
pub fn find_file(read: ReadAt, path: &[&str]) -> Result<Option<UdfFile>> {
    let volume = Volume::open(read)?;
    let mut node = volume.node(volume.root, read)?;
    for name in path {
        if !node.directory {
            return Ok(None);
        }
        let Some(block) = volume.find(&node, name, read)? else {
            return Ok(None);
        };
        node = volume.node(block, read)?;
    }
    match node.data {
        Data::Extents(extents) if !node.directory => Ok(Some(UdfFile {
            length: node.length,
            extents,
        })),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u64 = 300;

    fn put(image: &mut Vec<u8>, sector: u64, bytes: &[u8]) {
        let at = (sector * SECTOR) as usize;
        if image.len() < at + bytes.len() {
            image.resize((at + bytes.len()).div_ceil(2048) * 2048, 0);
        }
        image[at..at + bytes.len()].copy_from_slice(bytes);
    }
    /// 填好标签（编号与校验和）
    fn seal(mut bytes: Vec<u8>, id: u16) -> Vec<u8> {
        bytes[..2].copy_from_slice(&id.to_le_bytes());
        bytes[4] = 0;
        bytes[4] = bytes[..16]
            .iter()
            .fold(0, |sum: u8, b| sum.wrapping_add(*b));
        bytes
    }
    fn descriptor(id: u16, fields: &[(usize, u32)]) -> Vec<u8> {
        let mut bytes = vec![0; 512];
        for (at, value) in fields {
            bytes[*at..*at + 4].copy_from_slice(&value.to_le_bytes());
        }
        seal(bytes, id)
    }
    fn file(directory: bool, length: u32, block: u32, extended: bool) -> Vec<u8> {
        let (sizes, body) = if extended { (208, 216) } else { (168, 176) };
        let mut bytes = descriptor(
            if extended { 266 } else { 261 },
            &[
                (56, length),
                (sizes + 4, 8),
                (body, length),
                (body + 4, block),
            ],
        );
        bytes[27] = if directory { 4 } else { 5 };
        bytes
    }
    fn identifier(name: &str, block: u32, wide: bool) -> Vec<u8> {
        let mut raw = vec![if wide { 16 } else { 8 }];
        if wide {
            raw.extend(name.encode_utf16().flat_map(u16::to_be_bytes));
        } else {
            raw.extend(name.bytes());
        }
        let mut bytes = vec![0; (38 + raw.len()).div_ceil(4) * 4];
        bytes[19] = raw.len() as u8;
        bytes[24..28].copy_from_slice(&block.to_le_bytes());
        bytes[38..38 + raw.len()].copy_from_slice(&raw);
        seal(bytes, 257)
    }
    fn image() -> Vec<u8> {
        let mut out = Vec::new();
        put(&mut out, 256, &descriptor(2, &[(16, 4 * 2048), (20, 32)]));
        put(&mut out, 32, &descriptor(5, &[(188, START as u32)]));
        let mut volume = descriptor(6, &[(212, 2048), (252, 0)]);
        volume[440] = 1;
        put(&mut out, 33, &seal(volume, 6));
        put(&mut out, 34, &descriptor(8, &[]));
        // 分区：0 文件集、1 根目录、2 根目录内容、3 sources、4 它的内容、5 install.wim、10 内容
        put(&mut out, START, &descriptor(256, &[(404, 1)]));
        let root = [
            identifier("readme.txt", 9, false),
            identifier("Sources", 3, false),
        ]
        .concat();
        put(
            &mut out,
            START + 1,
            &file(true, root.len() as u32, 2, false),
        );
        put(&mut out, START + 2, &root);
        let sources = [
            identifier("boot.wim", 9, true),
            identifier("install.wim", 5, true),
        ]
        .concat();
        put(
            &mut out,
            START + 3,
            &file(true, sources.len() as u32, 4, true),
        );
        put(&mut out, START + 4, &sources);
        put(&mut out, START + 5, &file(false, 5000, 10, true));
        put(&mut out, START + 10, &[b'W'; 6000]);
        out
    }
    fn locate(image: &[u8], path: &[&str]) -> Result<Option<UdfFile>> {
        let mut read = |offset: u64, length: usize| {
            image
                .get(offset as usize..offset as usize + length)
                .map(<[u8]>::to_vec)
                .ok_or_else(|| Error::from(ErrorKind::UnexpectedEof))
        };
        find_file(&mut read, path)
    }

    #[test]
    fn finds_install_images_inside_a_udf_disc() {
        let image = image();
        assert_eq!(
            locate(&image, &["sources", "INSTALL.WIM"]).unwrap(),
            Some(UdfFile {
                length: 5000,
                extents: vec![((START + 10) * SECTOR, 5000)],
            })
        );
        assert_eq!(locate(&image, &["sources", "install.esd"]).unwrap(), None);
        assert!(locate(&image, &["readme.txt", "x"]).is_err());
        assert_eq!(locate(&image, &["sources"]).unwrap(), None);
    }

    #[test]
    fn other_discs_and_damage_are_errors() {
        assert!(locate(&vec![0; 700 * 2048], &["a"]).is_err());
        assert!(locate(b"short", &["a"]).is_err());
        let mut damaged = image();
        damaged[(START as usize + 2) * 2048 + 1] ^= 0x55;
        assert!(locate(&damaged, &["sources", "install.wim"]).is_err());
    }
}
