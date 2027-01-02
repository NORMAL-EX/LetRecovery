// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 写 ZIP 文件：打包日志，以及把程序打成安装包（`program_package`）。只写不读，不支持超过 4 GB。
use std::io::{Read, Write};

use anyhow::{bail, Context, Result};

/// 逐块计算 CRC-32：从 `u32::MAX` 开始，最后按位取反
pub fn crc_step(mut crc: u32, bytes: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        std::array::from_fn(|index| {
            (0..8).fold(index as u32, |value, _| {
                if value & 1 == 1 {
                    0xEDB8_8320 ^ (value >> 1)
                } else {
                    value >> 1
                }
            })
        })
    });
    for byte in bytes {
        crc = table[((crc ^ u32::from(*byte)) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc
}

pub fn crc32(bytes: &[u8]) -> u32 {
    !crc_step(u32::MAX, bytes)
}

#[derive(Default)]
pub struct Zip {
    offset: u64,
    central: Vec<u8>,
    count: u16,
}

impl Zip {
    /// 原样存放：内容大多已经压缩过，再压省不了多少
    pub fn add(
        &mut self,
        output: &mut impl Write,
        name: &str,
        size: u64,
        crc: u32,
        content: &mut dyn Read,
    ) -> Result<()> {
        self.entry(output, name, 0, (size, size), crc, content)
    }

    /// 压缩后存放
    pub fn add_text(&mut self, output: &mut impl Write, name: &str, data: &[u8]) -> Result<()> {
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data)?;
        let packed = encoder.finish()?;
        let sizes = (packed.len() as u64, data.len() as u64);
        self.entry(output, name, 8, sizes, crc32(data), &mut &packed[..])
    }

    /// `sizes`：(存放的大小, 原来的大小)
    fn entry(
        &mut self,
        output: &mut impl Write,
        name: &str,
        method: u16,
        sizes: (u64, u64),
        crc: u32,
        content: &mut dyn Read,
    ) -> Result<()> {
        let size = sizes.0;
        let (Ok(size32), Ok(full32), Ok(offset32)) = (
            u32::try_from(size),
            u32::try_from(sizes.1),
            u32::try_from(self.offset),
        ) else {
            bail!("the archive would be larger than 4 GB");
        };
        // 版本 2.0、文件名用 UTF-8、压缩方式、固定的日期
        let mut fields = Vec::with_capacity(26);
        for value in [20_u16, 0x0800, method, 0, 0x5A21] {
            fields.extend_from_slice(&value.to_le_bytes());
        }
        for value in [crc, size32, full32] {
            fields.extend_from_slice(&value.to_le_bytes());
        }
        fields.extend_from_slice(&u16::try_from(name.len())?.to_le_bytes());
        fields.extend_from_slice(&0_u16.to_le_bytes());

        output.write_all(&0x0403_4B50_u32.to_le_bytes())?;
        output.write_all(&fields)?;
        output.write_all(name.as_bytes())?;
        if std::io::copy(&mut content.take(size), output)? != size {
            bail!("{name} changed while it was being packed");
        }
        self.offset += 30 + name.len() as u64 + size;

        self.central
            .extend_from_slice(&0x0201_4B50_u32.to_le_bytes());
        self.central.extend_from_slice(&20_u16.to_le_bytes());
        self.central.extend_from_slice(&fields);
        // 注释长度、磁盘号、内部属性、外部属性
        self.central.extend_from_slice(&[0; 10]);
        self.central.extend_from_slice(&offset32.to_le_bytes());
        self.central.extend_from_slice(name.as_bytes());
        self.count = self.count.checked_add(1).context("too many files")?;
        Ok(())
    }

    pub fn finish(self, output: &mut impl Write, comment: &[u8]) -> Result<()> {
        let offset = u32::try_from(self.offset).context("the archive would be larger than 4 GB")?;
        output.write_all(&self.central)?;
        output.write_all(&0x0605_4B50_u32.to_le_bytes())?;
        output.write_all(&[0; 4])?;
        output.write_all(&self.count.to_le_bytes())?;
        output.write_all(&self.count.to_le_bytes())?;
        output.write_all(&u32::try_from(self.central.len())?.to_le_bytes())?;
        output.write_all(&offset.to_le_bytes())?;
        output.write_all(&(comment.len() as u16).to_le_bytes())?;
        output.write_all(comment)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_match_the_published_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn entries_are_listed_in_the_central_directory() {
        let mut output = Vec::new();
        let mut zip = Zip::default();
        zip.add(&mut output, "a.bin", 3, crc32(b"abc"), &mut &b"abc"[..])
            .unwrap();
        let text = "log line\n".repeat(500);
        zip.add_text(&mut output, "日志/b.log", text.as_bytes())
            .unwrap();
        // 内容比声明的短：不能写出坏的压缩包
        assert!(zip
            .add(&mut Vec::new(), "c", 9, 0, &mut &b"abc"[..])
            .is_err());
        let size = output.len();
        zip.finish(&mut output, b"note").unwrap();
        assert!(size < text.len());
        assert!(output.ends_with(b"note"));
        let end = output.len() - 4 - 22;
        assert_eq!(&output[end..end + 4], b"PK\x05\x06");
        assert_eq!(output[end + 10], 2);
    }
}
