// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! WIM 层的子树合并：把只含一个目录子树的小 WIM 直接并进大 WIM 的指定镜像，替换同一路径下的内容。
//!
//! 用途：PE 镜像里 `X:\Program Files\LetRecoveryPE` 的增量更新。发布工具用 [`extract_subtree`] 从官方 PE WIM
//! 里取出这个目录，得到一个只含它的小 WIM（压缩数据原样拷贝，压缩方式与块大小和 PE WIM 完全相同）；
//! 客户端下载这个小 WIM 后用 [`merge_subtree`] 写出新的 PE WIM：
//!
//! - 文件数据**不解压、不重新压缩**：大 WIM 与小 WIM 里的数据块按原样拷进新文件，只按 SHA-1 去重；
//! - 只解开、改写目标镜像的元数据（目录树 + 安全描述符），其余镜像的元数据也原样拷贝；
//! - 安全描述符按字节去重后追加，硬链接组号重新分配，引用计数按所有镜像重新统计（与 wimlib 写出时相同的口径）；
//! - XML 里目标镜像的 DIRCOUNT / FILECOUNT / TOTALBYTES / HARDLINKBYTES / LASTMODIFICATIONTIME 与整个文件的
//!   TOTALBYTES 按 wimlib 的口径更新；启动索引与启动镜像的元数据位置跟着更新；原文件有完整性表时重新算一份。
//!
//! 只依赖标准库与 `libloading`（块压缩 / 解压借用 wimlib 公开的压缩器 API，见 [`WimlibCodec`]），
//! 格式细节按 wimlib 源码（dentry.c、security.c、blob_table.c、resource.c、write.c、xml.c）实现。
//! 不支持：分卷 WIM、可流式（pipable）WIM、固实（solid / LZMS 固实块）资源——遇到时返回错误，由调用方改用其他更新方式。

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// SHA-1 摘要（WIM 用它标识数据块）
pub type Hash = [u8; 20];
const ZERO_HASH: Hash = [0; 20];

const HEADER_SIZE: usize = 208;
const MAGIC: &[u8; 8] = b"MSWIM\0\0\0";
const VERSION_SOLID: u32 = 0xE00;
const VERSION_DEFAULT: u32 = 0x10D00;

const HDR_FLAG_COMPRESSION: u32 = 0x0000_0002;
const HDR_FLAG_SPANNED: u32 = 0x0000_0008;
const HDR_FLAG_RESOURCE_ONLY: u32 = 0x0000_0010;
const HDR_FLAG_METADATA_ONLY: u32 = 0x0000_0020;
const HDR_FLAG_WRITE_IN_PROGRESS: u32 = 0x0000_0040;
const HDR_FLAG_COMPRESS_XPRESS: u32 = 0x0002_0000;
const HDR_FLAG_COMPRESS_LZX: u32 = 0x0004_0000;
const HDR_FLAG_COMPRESS_LZMS: u32 = 0x0008_0000;
const HDR_FLAG_COMPRESS_XPRESS_2: u32 = 0x0020_0000;

const RES_FLAG_METADATA: u8 = 0x02;
const RES_FLAG_COMPRESSED: u8 = 0x04;
const RES_FLAG_SPANNED: u8 = 0x08;
const RES_FLAG_SOLID: u8 = 0x10;

const ATTR_DIRECTORY: u32 = 0x10;
const ATTR_REPARSE_POINT: u32 = 0x400;

const DENTRY_FIXED: usize = 102;
const STREAM_FIXED: usize = 38;
const NO_SECURITY: u32 = 0xFFFF_FFFF;

/// 防止损坏或恶意的元数据把内存撑爆（与 wimlib 相同的思路：元数据最多是文件大小的 512 倍）
const METADATA_EXPANSION_LIMIT: u64 = 512;
const MAX_DEPTH: usize = 16384;

fn align8(v: u64) -> u64 {
    (v + 7) & !7
}

fn le16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn le32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn le64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}
fn put32(b: &mut [u8], o: usize, v: u32) {
    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
}
fn put64(b: &mut [u8], o: usize, v: u64) {
    b[o..o + 8].copy_from_slice(&v.to_le_bytes());
}

// ───────────────────────────── SHA-1 ─────────────────────────────

/// SHA-1（只用于元数据资源与测试；数据块不重新计算）
pub fn sha1(data: &[u8]) -> Hash {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut w = [0u32; 80];
    for block in msg.chunks_exact(64) {
        for (i, word) in w.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

/// 摘要的十六进制表示（日志、错误信息用）
pub fn hash_hex(h: &Hash) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

// ───────────────────────────── 压缩 ─────────────────────────────

/// WIM 的压缩方式（与 wimlib 的 enum wimlib_compression_type 取值相同）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compression {
    None = 0,
    Xpress = 1,
    Lzx = 2,
    Lzms = 3,
}

/// 块压缩 / 解压。只用于元数据资源；文件数据始终原样拷贝
pub trait Codec {
    /// 解压一个块，`out_len` 是解压后的大小
    fn decompress(
        &self,
        kind: Compression,
        chunk_size: u32,
        input: &[u8],
        out_len: usize,
    ) -> Result<Vec<u8>, String>;
    /// 压缩一个块；压不小时返回 None（按原样存放）
    fn compress(&self, kind: Compression, chunk_size: u32, input: &[u8]) -> Option<Vec<u8>>;
}

type FnGlobalInit = unsafe extern "C" fn(flags: i32) -> i32;
type FnCreateCompressor = unsafe extern "C" fn(
    ctype: i32,
    max_block: usize,
    level: u32,
    out: *mut *mut std::ffi::c_void,
) -> i32;
type FnCompress = unsafe extern "C" fn(
    input: *const u8,
    in_len: usize,
    out: *mut u8,
    out_avail: usize,
    c: *mut std::ffi::c_void,
) -> usize;
type FnFreeCompressor = unsafe extern "C" fn(c: *mut std::ffi::c_void);
type FnCreateDecompressor =
    unsafe extern "C" fn(ctype: i32, max_block: usize, out: *mut *mut std::ffi::c_void) -> i32;
type FnDecompress = unsafe extern "C" fn(
    input: *const u8,
    in_len: usize,
    out: *mut u8,
    out_len: usize,
    d: *mut std::ffi::c_void,
) -> i32;
type FnFreeDecompressor = unsafe extern "C" fn(d: *mut std::ffi::c_void);

/// 用 wimlib 公开的压缩器 API 做块压缩 / 解压（Windows 上是 libwim-15.dll，Linux 上是 libwim.so.15）
pub struct WimlibCodec {
    _lib: libloading::Library,
    create_compressor: FnCreateCompressor,
    compress: FnCompress,
    free_compressor: FnFreeCompressor,
    create_decompressor: FnCreateDecompressor,
    decompress: FnDecompress,
    free_decompressor: FnFreeDecompressor,
}

impl WimlibCodec {
    /// 加载 wimlib 动态库（路径或库名）
    pub fn load(path: impl AsRef<std::ffi::OsStr>) -> Result<Self, String> {
        // SAFETY: 加载的是 wimlib
        let lib = unsafe { libloading::Library::new(path.as_ref()) }
            .map_err(|e| format!("无法加载 wimlib: {e}"))?;
        Self::from_library(lib)
    }

    /// 用已经加载的 wimlib 创建
    pub fn from_library(lib: libloading::Library) -> Result<Self, String> {
        // SAFETY: 下面取的都是 wimlib 公开 API 的符号，签名与 wimlib.h 一致
        unsafe {
            fn sym<T: Copy>(lib: &libloading::Library, name: &[u8]) -> Result<T, String> {
                unsafe {
                    lib.get::<T>(name).map(|s| *s).map_err(|e| {
                        format!(
                            "wimlib 缺少 {}: {e}",
                            String::from_utf8_lossy(&name[..name.len() - 1])
                        )
                    })
                }
            }
            let init: FnGlobalInit = sym(&lib, b"wimlib_global_init\0")?;
            let _ = init(0);
            Ok(Self {
                create_compressor: sym(&lib, b"wimlib_create_compressor\0")?,
                compress: sym(&lib, b"wimlib_compress\0")?,
                free_compressor: sym(&lib, b"wimlib_free_compressor\0")?,
                create_decompressor: sym(&lib, b"wimlib_create_decompressor\0")?,
                decompress: sym(&lib, b"wimlib_decompress\0")?,
                free_decompressor: sym(&lib, b"wimlib_free_decompressor\0")?,
                _lib: lib,
            })
        }
    }
}

impl Codec for WimlibCodec {
    fn decompress(
        &self,
        kind: Compression,
        chunk_size: u32,
        input: &[u8],
        out_len: usize,
    ) -> Result<Vec<u8>, String> {
        let mut out = vec![0u8; out_len];
        // SAFETY: 缓冲区长度与传入的长度一致；解压器用完即释放
        unsafe {
            let mut d = std::ptr::null_mut();
            let r = (self.create_decompressor)(
                kind as i32,
                chunk_size.max(out_len as u32) as usize,
                &mut d,
            );
            if r != 0 || d.is_null() {
                return Err(format!("无法创建解压器（错误 {r}）"));
            }
            let r = (self.decompress)(input.as_ptr(), input.len(), out.as_mut_ptr(), out_len, d);
            (self.free_decompressor)(d);
            if r != 0 {
                return Err("元数据块解压失败（数据损坏）".into());
            }
        }
        Ok(out)
    }

    fn compress(&self, kind: Compression, chunk_size: u32, input: &[u8]) -> Option<Vec<u8>> {
        if input.len() < 2 {
            return None;
        }
        let mut out = vec![0u8; input.len() - 1];
        // SAFETY: 输出缓冲区比输入小 1 字节：压不小时 wimlib 返回 0
        unsafe {
            let mut c = std::ptr::null_mut();
            let r = (self.create_compressor)(
                kind as i32,
                chunk_size.max(input.len() as u32) as usize,
                0,
                &mut c,
            );
            if r != 0 || c.is_null() {
                return None;
            }
            let n = (self.compress)(input.as_ptr(), input.len(), out.as_mut_ptr(), out.len(), c);
            (self.free_compressor)(c);
            if n == 0 || n >= input.len() {
                return None;
            }
            out.truncate(n);
        }
        Some(out)
    }
}

// ───────────────────────────── 文件头与资源 ─────────────────────────────

/// 资源头（24 字节）：在 WIM 里的大小（56 位）、标志、偏移、原始大小
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResHdr {
    pub size_in_wim: u64,
    pub flags: u8,
    pub offset: u64,
    pub original_size: u64,
}

impl ResHdr {
    fn parse(b: &[u8]) -> Self {
        let mut size = [0u8; 8];
        size[..7].copy_from_slice(&b[..7]);
        Self {
            size_in_wim: u64::from_le_bytes(size),
            flags: b[7],
            offset: le64(b, 8),
            original_size: le64(b, 16),
        }
    }
    fn write(&self, b: &mut [u8]) {
        b[..7].copy_from_slice(&self.size_in_wim.to_le_bytes()[..7]);
        b[7] = self.flags;
        put64(b, 8, self.offset);
        put64(b, 16, self.original_size);
    }
}

#[derive(Clone, Debug)]
struct Header {
    raw: [u8; HEADER_SIZE],
    version: u32,
    flags: u32,
    chunk_size: u32,
    part: u16,
    total_parts: u16,
    image_count: u32,
    blob_table: ResHdr,
    xml: ResHdr,
    boot_idx: u32,
}

impl Header {
    fn parse(raw: [u8; HEADER_SIZE]) -> Result<Self, String> {
        if &raw[..8] != MAGIC {
            return Err(if &raw[..8] == b"WLPWM\0\0\0" {
                "不支持可流式（pipable）WIM".into()
            } else {
                "不是 WIM 文件".into()
            });
        }
        if le32(&raw, 8) as usize != HEADER_SIZE {
            return Err("WIM 文件头大小不正确".into());
        }
        Ok(Self {
            version: le32(&raw, 12),
            flags: le32(&raw, 16),
            chunk_size: le32(&raw, 20),
            part: le16(&raw, 40),
            total_parts: le16(&raw, 42),
            image_count: le32(&raw, 44),
            blob_table: ResHdr::parse(&raw[48..72]),
            xml: ResHdr::parse(&raw[72..96]),
            boot_idx: le32(&raw, 120),
            raw,
        })
    }

    fn compression(&self) -> Result<Compression, String> {
        if self.flags & HDR_FLAG_COMPRESSION == 0 {
            return Ok(Compression::None);
        }
        let f = self.flags;
        if f & HDR_FLAG_COMPRESS_LZMS != 0 {
            Ok(Compression::Lzms)
        } else if f & HDR_FLAG_COMPRESS_LZX != 0 {
            Ok(Compression::Lzx)
        } else if f & (HDR_FLAG_COMPRESS_XPRESS | HDR_FLAG_COMPRESS_XPRESS_2) != 0 {
            Ok(Compression::Xpress)
        } else {
            Err("WIM 标明已压缩但没有压缩方式".into())
        }
    }
}

/// 数据块表的一项（50 字节）
#[derive(Clone, Debug)]
struct BlobEntry {
    res: ResHdr,
    refcnt: u32,
    hash: Hash,
}

/// 打开的 WIM：文件头、数据块表（按摘要）、各镜像元数据资源（按镜像顺序）、XML
pub struct WimFile {
    file: File,
    header: Header,
    compression: Compression,
    blobs: HashMap<Hash, BlobEntry>,
    metadata: Vec<BlobEntry>,
    xml: String,
    file_len: u64,
}

impl WimFile {
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| format!("无法打开 {}: {e}", path.display()))?;
        let file_len = file.metadata().map_err(|e| e.to_string())?.len();
        let mut raw = [0u8; HEADER_SIZE];
        file.read_exact(&mut raw)
            .map_err(|_| "WIM 文件太短".to_string())?;
        let header = Header::parse(raw)?;
        if header.total_parts != 1 || header.part != 1 || header.flags & HDR_FLAG_SPANNED != 0 {
            return Err("不支持分卷 WIM".into());
        }
        if header.flags
            & (HDR_FLAG_RESOURCE_ONLY | HDR_FLAG_METADATA_ONLY | HDR_FLAG_WRITE_IN_PROGRESS)
            != 0
        {
            return Err("WIM 不完整（只有资源 / 只有元数据 / 写入未完成）".into());
        }
        // 版本 0xE00 只说明可能有固实资源（LZMS 的 WIM 都是这个版本）；真正的固实资源在读数据块表时逐项拒绝
        if header.version != VERSION_SOLID && header.version != VERSION_DEFAULT {
            return Err(format!("不支持的 WIM 版本 0x{:X}", header.version));
        }
        let compression = header.compression()?;
        if compression != Compression::None && !header.chunk_size.is_power_of_two() {
            return Err("WIM 的块大小不正确".into());
        }
        let mut w = Self {
            file,
            header,
            compression,
            blobs: HashMap::new(),
            metadata: Vec::new(),
            xml: String::new(),
            file_len,
        };
        let table_res = w.header.blob_table;
        if table_res.flags & RES_FLAG_COMPRESSED != 0 {
            return Err("不支持压缩的数据块表".into());
        }
        let table = w.read_raw(&table_res)?;
        if table.len() % 50 != 0 {
            return Err("数据块表大小不正确".into());
        }
        for e in table.chunks_exact(50) {
            let res = ResHdr::parse(&e[..24]);
            let entry = BlobEntry {
                res,
                refcnt: le32(e, 26),
                hash: e[30..50].try_into().unwrap(),
            };
            if res.flags & (RES_FLAG_SOLID | RES_FLAG_SPANNED) != 0 {
                return Err("不支持固实（solid）或分卷资源".into());
            }
            if res.flags & RES_FLAG_METADATA != 0 {
                if (w.metadata.len() as u32) < w.header.image_count {
                    w.metadata.push(entry);
                }
            } else if entry.hash != ZERO_HASH {
                w.blobs.entry(entry.hash).or_insert(entry);
            }
        }
        if w.metadata.len() as u32 != w.header.image_count {
            return Err("镜像数与元数据资源数不一致".into());
        }
        let xml_res = w.header.xml;
        if xml_res.size_in_wim > 0 {
            let xml = w.read_resource(&xml_res, None)?;
            w.xml = decode_utf16_xml(&xml);
        }
        Ok(w)
    }

    pub fn image_count(&self) -> u32 {
        self.header.image_count
    }

    pub fn boot_index(&self) -> u32 {
        self.header.boot_idx
    }

    pub fn compression(&self) -> Compression {
        self.compression
    }

    pub fn chunk_size(&self) -> u32 {
        self.header.chunk_size
    }

    fn read_raw(&mut self, res: &ResHdr) -> Result<Vec<u8>, String> {
        if res
            .offset
            .checked_add(res.size_in_wim)
            .is_none_or(|end| end > self.file_len)
        {
            return Err("资源超出文件范围".into());
        }
        self.file
            .seek(SeekFrom::Start(res.offset))
            .map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; res.size_in_wim as usize];
        self.file.read_exact(&mut buf).map_err(|e| e.to_string())?;
        Ok(buf)
    }

    /// 读出一个资源的原始内容（压缩的按块解开）
    fn read_resource(
        &mut self,
        res: &ResHdr,
        codec: Option<&dyn Codec>,
    ) -> Result<Vec<u8>, String> {
        let stored = self.read_raw(res)?;
        if res.flags & RES_FLAG_COMPRESSED == 0 {
            if res.size_in_wim != res.original_size {
                return Err("未压缩资源的大小不一致".into());
            }
            return Ok(stored);
        }
        let codec = codec.ok_or("需要解压器")?;
        decompress_resource(
            &stored,
            res.original_size,
            self.compression,
            self.header.chunk_size,
            codec,
        )
    }

    /// 读出并解析第 `image` 个镜像（从 1 开始）的元数据
    pub fn load_image(&mut self, image: u32, codec: &dyn Codec) -> Result<Image, String> {
        let entry = self
            .metadata
            .get(image.wrapping_sub(1) as usize)
            .cloned()
            .ok_or_else(|| format!("WIM 没有第 {image} 个镜像"))?;
        if self.file_len > 0 && entry.res.original_size / METADATA_EXPANSION_LIMIT > self.file_len {
            return Err("元数据资源大小异常".into());
        }
        let buf = self.read_resource(&entry.res, Some(codec))?;
        if sha1(&buf) != entry.hash {
            return Err(format!("第 {image} 个镜像的元数据已损坏（SHA-1 不符）"));
        }
        parse_metadata(&buf)
    }

    fn copy_raw_to(&mut self, res: &ResHdr, out: &mut impl Write) -> Result<(), String> {
        if res
            .offset
            .checked_add(res.size_in_wim)
            .is_none_or(|end| end > self.file_len)
        {
            return Err("资源超出文件范围".into());
        }
        self.file
            .seek(SeekFrom::Start(res.offset))
            .map_err(|e| e.to_string())?;
        let mut left = res.size_in_wim;
        let mut buf = vec![0u8; 1 << 20];
        while left > 0 {
            let n = left.min(buf.len() as u64) as usize;
            self.file
                .read_exact(&mut buf[..n])
                .map_err(|e| e.to_string())?;
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            left -= n as u64;
        }
        Ok(())
    }

    /// 数据块的原始大小（不存在时为 None）
    pub fn blob_size(&self, hash: &Hash) -> Option<u64> {
        self.blobs.get(hash).map(|b| b.res.original_size)
    }
}

fn decompress_resource(
    stored: &[u8],
    original: u64,
    kind: Compression,
    chunk_size: u32,
    codec: &dyn Codec,
) -> Result<Vec<u8>, String> {
    if kind == Compression::None {
        return Err("资源标为压缩，但 WIM 没有压缩方式".into());
    }
    let chunk = chunk_size as u64;
    let num_chunks = original.div_ceil(chunk);
    if num_chunks == 0 {
        return Ok(Vec::new());
    }
    let entry_size: u64 = if original > u32::MAX as u64 { 8 } else { 4 };
    let table_size = (num_chunks - 1) * entry_size;
    if table_size > stored.len() as u64 {
        return Err("块表超出资源范围".into());
    }
    let data = &stored[table_size as usize..];
    let mut starts = Vec::with_capacity(num_chunks as usize);
    starts.push(0u64);
    for i in 0..(num_chunks - 1) as usize {
        let o = i * entry_size as usize;
        starts.push(if entry_size == 4 {
            le32(stored, o) as u64
        } else {
            le64(stored, o)
        });
    }
    let mut out = Vec::with_capacity(original as usize);
    for i in 0..num_chunks as usize {
        let usize_ = if i as u64 == num_chunks - 1 && !original.is_multiple_of(chunk) {
            original % chunk
        } else {
            chunk
        } as usize;
        let start = starts[i];
        let end = if i as u64 == num_chunks - 1 {
            data.len() as u64
        } else {
            starts[i + 1]
        };
        if end < start || end > data.len() as u64 {
            return Err("块表的偏移不正确".into());
        }
        let csize = (end - start) as usize;
        if csize == 0 || csize > usize_ {
            return Err("块大小不正确".into());
        }
        let c = &data[start as usize..end as usize];
        if csize == usize_ {
            out.extend_from_slice(c);
        } else {
            out.extend_from_slice(&codec.decompress(kind, chunk_size, c, usize_)?);
        }
    }
    Ok(out)
}

/// 按 WIM 的分块格式压缩：(存放的字节, 是否压缩)。整体压不小时按原样存放
fn compress_resource(
    data: &[u8],
    kind: Compression,
    chunk_size: u32,
    codec: Option<&dyn Codec>,
) -> (Vec<u8>, bool) {
    let Some(codec) = codec.filter(|_| kind != Compression::None && !data.is_empty()) else {
        return (data.to_vec(), false);
    };
    let chunk = chunk_size as usize;
    let chunks: Vec<&[u8]> = data.chunks(chunk).collect();
    let entry_size = if data.len() as u64 > u32::MAX as u64 {
        8
    } else {
        4
    };
    let mut table = Vec::with_capacity((chunks.len() - 1) * entry_size);
    let mut body = Vec::new();
    for (i, c) in chunks.iter().enumerate() {
        if i > 0 {
            let off = body.len() as u64;
            if entry_size == 4 {
                table.extend_from_slice(&(off as u32).to_le_bytes());
            } else {
                table.extend_from_slice(&off.to_le_bytes());
            }
        }
        match codec.compress(kind, chunk_size, c) {
            Some(z) if z.len() < c.len() => body.extend_from_slice(&z),
            _ => body.extend_from_slice(c),
        }
    }
    if table.len() + body.len() >= data.len() {
        return (data.to_vec(), false);
    }
    table.extend_from_slice(&body);
    (table, true)
}

fn decode_utf16_xml(raw: &[u8]) -> String {
    let body = raw.strip_prefix(&[0xFF, 0xFE]).unwrap_or(raw);
    let units: Vec<u16> = body
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

fn encode_utf16_xml(s: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for u in s.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

// ───────────────────────────── 元数据（目录树） ─────────────────────────────

/// 一个目录项：原始字节（固定部分 + 名称 + 附加数据，长度是 8 的倍数）、附加流项、子项
#[derive(Clone, Debug)]
pub struct Node {
    raw: Vec<u8>,
    streams: Vec<Vec<u8>>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn attributes(&self) -> u32 {
        le32(&self.raw, 0x08)
    }
    pub fn is_dir(&self) -> bool {
        self.attributes() & ATTR_DIRECTORY != 0
    }
    fn is_reparse(&self) -> bool {
        self.attributes() & ATTR_REPARSE_POINT != 0
    }
    fn security_id(&self) -> u32 {
        le32(&self.raw, 0x0C)
    }
    fn set_security_id(&mut self, v: u32) {
        put32(&mut self.raw, 0x0C, v);
    }
    fn set_subdir_offset(&mut self, v: u64) {
        put64(&mut self.raw, 0x10, v);
    }
    /// 硬链接组号（重解析点没有，返回 0）
    fn hard_link_id(&self) -> u64 {
        if self.is_reparse() {
            0
        } else {
            le64(&self.raw, 0x58)
        }
    }
    fn set_hard_link_id(&mut self, v: u64) {
        if !self.is_reparse() {
            put64(&mut self.raw, 0x58, v);
        }
    }
    fn name_bytes(&self) -> &[u8] {
        let n = le16(&self.raw, 0x64) as usize;
        &self.raw[DENTRY_FIXED..DENTRY_FIXED + n]
    }
    /// 文件名
    pub fn name(&self) -> String {
        let units: Vec<u16> = self
            .name_bytes()
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    }
    /// 短文件名（8.3，DISM 捕获的镜像里常有；没有时为空）
    pub fn short_name(&self) -> String {
        let n = le16(&self.raw, 0x64) as usize;
        let s = le16(&self.raw, 0x62) as usize;
        let start = DENTRY_FIXED + if n > 0 { n + 2 } else { 0 };
        let units: Vec<u16> = self.raw[start..start + s]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    }
    /// 设置短文件名（空串为去掉）。目录项末尾的附加数据（标签项）保留
    pub fn set_short_name(&mut self, short: &str) {
        let n = le16(&self.raw, 0x64) as usize;
        let old_short = le16(&self.raw, 0x62) as usize;
        let names_end = DENTRY_FIXED
            + if n > 0 { n + 2 } else { 0 }
            + if old_short > 0 { old_short + 2 } else { 0 };
        let extra = self.raw[align8(names_end as u64) as usize..].to_vec();
        let short16: Vec<u8> = short.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let mut raw = self.raw[..DENTRY_FIXED + if n > 0 { n + 2 } else { 0 }].to_vec();
        if !short16.is_empty() {
            raw.extend_from_slice(&short16);
            raw.extend_from_slice(&[0, 0]);
        }
        while !raw.len().is_multiple_of(8) {
            raw.push(0);
        }
        raw.extend_from_slice(&extra);
        raw[0x62..0x64].copy_from_slice(&(short16.len() as u16).to_le_bytes());
        let len = raw.len() as u64;
        put64(&mut raw, 0, len);
        self.raw = raw;
    }
    /// 子项（可修改）
    pub fn children_mut(&mut self) -> &mut Vec<Node> {
        &mut self.children
    }
    /// 引用的数据块：主摘要与每个附加流的摘要（全零的不算），按出现次数（与 wimlib 统计引用的口径相同）
    pub fn hashes(&self) -> Vec<Hash> {
        let mut out = Vec::new();
        let main: Hash = self.raw[0x40..0x54].try_into().unwrap();
        if main != ZERO_HASH {
            out.push(main);
        }
        for s in &self.streams {
            let h: Hash = s[16..36].try_into().unwrap();
            if h != ZERO_HASH {
                out.push(h);
            }
        }
        out
    }
    fn encoded_len(&self) -> u64 {
        self.raw.len() as u64 + self.streams.iter().map(|s| s.len() as u64).sum::<u64>()
    }
    fn for_each<'a>(&'a self, f: &mut impl FnMut(&'a Node)) {
        f(self);
        for c in &self.children {
            c.for_each(f);
        }
    }
    fn for_each_mut(&mut self, f: &mut impl FnMut(&mut Node)) {
        f(self);
        for c in &mut self.children {
            c.for_each_mut(f);
        }
    }
}

/// 一个镜像的元数据：安全描述符表与目录树
#[derive(Clone, Debug)]
pub struct Image {
    pub security: Vec<Vec<u8>>,
    pub root: Node,
}

fn parse_metadata(buf: &[u8]) -> Result<Image, String> {
    if buf.len() < 8 {
        return Err("元数据太短".into());
    }
    // 安全数据：总长度（8 字节对齐；0 表示 8）、条目数、各条大小、描述符
    let mut total = align8(le32(buf, 0) as u64);
    if total == 0 {
        total = 8;
    }
    let n = le32(buf, 4) as u64;
    if total > buf.len() as u64 || 8 + n * 8 > total {
        return Err("安全描述符表不正确".into());
    }
    let mut security = Vec::with_capacity(n as usize);
    let mut p = 8 + n * 8;
    for i in 0..n {
        let size = le64(buf, (8 + i * 8) as usize);
        if size > u32::MAX as u64 || p + size > total {
            return Err("安全描述符表不正确".into());
        }
        security.push(buf[p as usize..(p + size) as usize].to_vec());
        p += size;
    }
    if align8(p) != total {
        return Err("安全描述符表长度不一致".into());
    }
    let mut offset = total;
    let root = read_dentry(buf, &mut offset)?.ok_or("元数据里没有根目录")?;
    if !root.is_dir() {
        return Err("镜像的根不是目录".into());
    }
    let mut root = root;
    let subdir = le64(&root.raw, 0x10);
    if subdir != 0 {
        let mut seen = HashSet::new();
        root.children = read_children(buf, subdir, 0, &mut seen)?;
    }
    Ok(Image { security, root })
}

fn read_children(
    buf: &[u8],
    start: u64,
    depth: usize,
    seen: &mut HashSet<u64>,
) -> Result<Vec<Node>, String> {
    if depth >= MAX_DEPTH {
        return Err("目录层级太深".into());
    }
    // 每个子项列表只能被一个目录引用：再次遇到同一位置说明目录结构有循环（或被篡改），直接拒绝，免得无限展开
    if !seen.insert(start) {
        return Err("目录结构有循环".into());
    }
    let mut out = Vec::new();
    let mut offset = start;
    while let Some(mut child) = read_dentry(buf, &mut offset)? {
        let subdir = le64(&child.raw, 0x10);
        // 与 wimlib 相同：只有目录的子项才读；非目录上的子项指针忽略
        if subdir != 0 && child.is_dir() {
            child.children = read_children(buf, subdir, depth + 1, seen)?;
        }
        out.push(child);
    }
    Ok(out)
}

/// 读一个目录项及其附加流项；遇到目录结束标记（长度 ≤ 8）时返回 None
fn read_dentry(buf: &[u8], offset: &mut u64) -> Result<Option<Node>, String> {
    let o = *offset;
    if o.checked_add(8).is_none_or(|e| e > buf.len() as u64) {
        return Err("目录项超出元数据范围".into());
    }
    let length = align8(le64(buf, o as usize));
    if length <= 8 {
        return Ok(None);
    }
    if length < DENTRY_FIXED as u64 || o.checked_add(length).is_none_or(|e| e > buf.len() as u64) {
        return Err("目录项长度不正确".into());
    }
    let mut raw = buf[o as usize..(o + length) as usize].to_vec();
    put64(&mut raw, 0, length);
    let short = le16(&raw, 0x62) as u64;
    let name = le16(&raw, 0x64) as u64;
    if !short.is_multiple_of(2) || !name.is_multiple_of(2) {
        return Err("目录项的名称不是有效的 UTF-16".into());
    }
    let min = DENTRY_FIXED as u64
        + if name > 0 { name + 2 } else { 0 }
        + if short > 0 { short + 2 } else { 0 };
    if length < min {
        return Err("目录项的名称超出范围".into());
    }
    let mut p = o + length;
    let num_streams = le16(&raw, 0x60);
    let mut streams = Vec::with_capacity(num_streams as usize);
    for _ in 0..num_streams {
        if p.checked_add(STREAM_FIXED as u64)
            .is_none_or(|e| e > buf.len() as u64)
        {
            return Err("流项超出元数据范围".into());
        }
        let len = align8(le64(buf, p as usize));
        if len < STREAM_FIXED as u64 || p.checked_add(len).is_none_or(|e| e > buf.len() as u64) {
            return Err("流项长度不正确".into());
        }
        let mut s = buf[p as usize..(p + len) as usize].to_vec();
        put64(&mut s, 0, len);
        let sn = le16(&s, 36) as u64;
        if !sn.is_multiple_of(2) || STREAM_FIXED as u64 + sn > len {
            return Err("流项的名称不正确".into());
        }
        streams.push(s);
        p += len;
    }
    *offset = p;
    Ok(Some(Node {
        raw,
        streams,
        children: Vec::new(),
    }))
}

/// 写出元数据：安全数据、根目录项与结束标记、然后各目录的子项（每个目录的子项连续存放并以结束标记收尾，
/// 按深度优先排列，与 wimlib 写出的布局相同）
fn serialize_metadata(img: &mut Image) -> Vec<u8> {
    let n = img.security.len();
    let mut sec_len = 8 + n as u64 * 8 + img.security.iter().map(|s| s.len() as u64).sum::<u64>();
    sec_len = align8(sec_len);
    // 第一遍：分配各目录子项列表的位置
    fn layout(node: &mut Node, offset: &mut u64) {
        if node.children.is_empty() {
            node.set_subdir_offset(0);
            return;
        }
        node.set_subdir_offset(*offset);
        *offset += node.children.iter().map(|c| c.encoded_len()).sum::<u64>() + 8;
        for c in &mut node.children {
            layout(c, offset);
        }
    }
    let mut offset = sec_len + img.root.encoded_len() + 8;
    layout(&mut img.root, &mut offset);
    let mut out = Vec::with_capacity(offset as usize);
    out.extend_from_slice(&(sec_len as u32).to_le_bytes());
    out.extend_from_slice(&(n as u32).to_le_bytes());
    for s in &img.security {
        out.extend_from_slice(&(s.len() as u64).to_le_bytes());
    }
    for s in &img.security {
        out.extend_from_slice(s);
    }
    while !(out.len() as u64).is_multiple_of(8) {
        out.push(0);
    }
    fn put_node(out: &mut Vec<u8>, node: &Node) {
        out.extend_from_slice(&node.raw);
        for s in &node.streams {
            out.extend_from_slice(s);
        }
    }
    fn put_lists(out: &mut Vec<u8>, node: &Node) {
        if node.children.is_empty() {
            return;
        }
        for c in &node.children {
            put_node(out, c);
        }
        out.extend_from_slice(&[0u8; 8]);
        for c in &node.children {
            put_lists(out, c);
        }
    }
    put_node(&mut out, &img.root);
    out.extend_from_slice(&[0u8; 8]);
    put_lists(&mut out, &img.root);
    debug_assert_eq!(out.len() as u64, offset);
    out
}

fn split_path(path: &str) -> Vec<String> {
    path.split(['/', '\\'])
        .filter(|c| !c.is_empty())
        .map(|c| c.to_string())
        .collect()
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_uppercase() == b.to_uppercase()
}

/// 按路径（大小写不敏感，`/` 或 `\` 分隔）找目录项
pub fn find<'a>(root: &'a Node, path: &str) -> Option<&'a Node> {
    let mut cur = root;
    for comp in split_path(path) {
        cur = cur.children.iter().find(|c| same_name(&c.name(), &comp))?;
    }
    Some(cur)
}

// ───────────────────────────── 统计与 XML ─────────────────────────────

/// 镜像统计（XML 里的 DIRCOUNT / FILECOUNT / TOTALBYTES / HARDLINKBYTES，口径与 wimlib 相同）
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageStats {
    pub dir_count: u64,
    pub file_count: u64,
    pub total_bytes: u64,
    pub hard_link_bytes: u64,
}

fn image_stats(root: &Node, size_of: &dyn Fn(&Hash) -> u64) -> ImageStats {
    let mut st = ImageStats::default();
    let mut seen_links: HashSet<u64> = HashSet::new();
    root.for_each(&mut |n| {
        if n.is_dir() {
            st.dir_count += 1;
        } else {
            st.file_count += 1;
        }
        let size: u64 = n.hashes().iter().map(size_of).sum();
        st.total_bytes += size;
        let link = n.hard_link_id();
        if link != 0 && !seen_links.insert(link) {
            st.hard_link_bytes += size;
        }
    });
    st
}

fn filetime_now() -> u64 {
    let since_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    (since_unix.as_secs() + 11_644_473_600) * 10_000_000 + since_unix.subsec_nanos() as u64 / 100
}

fn set_element(block: &mut String, tag: &str, value: &str) {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    if let (Some(a), Some(b)) = (block.find(&open), block.find(&close)) {
        if a < b {
            block.replace_range(a + open.len()..b, value);
            return;
        }
    }
    // 没有这个元素：加在 </IMAGE> 前面
    if let Some(end) = block.rfind("</IMAGE>") {
        block.insert_str(end, &format!("{open}{value}{close}"));
    }
}

fn time_xml(t: u64) -> String {
    format!(
        "<HIGHPART>0x{:08X}</HIGHPART><LOWPART>0x{:08X}</LOWPART>",
        (t >> 32) as u32,
        t as u32
    )
}

/// 改 XML 里第 `image` 个镜像的统计与修改时间
fn update_image_xml(xml: &str, image: u32, st: &ImageStats) -> String {
    let marker = format!("<IMAGE INDEX=\"{image}\"");
    let Some(start) = xml.find(&marker) else {
        return xml.to_string();
    };
    let Some(end_rel) = xml[start..].find("</IMAGE>") else {
        return xml.to_string();
    };
    let end = start + end_rel + "</IMAGE>".len();
    let mut block = xml[start..end].to_string();
    set_element(&mut block, "DIRCOUNT", &st.dir_count.to_string());
    set_element(&mut block, "FILECOUNT", &st.file_count.to_string());
    set_element(&mut block, "TOTALBYTES", &st.total_bytes.to_string());
    set_element(&mut block, "HARDLINKBYTES", &st.hard_link_bytes.to_string());
    set_element(
        &mut block,
        "LASTMODIFICATIONTIME",
        &time_xml(filetime_now()),
    );
    format!("{}{}{}", &xml[..start], block, &xml[end..])
}

/// 整个 WIM 的 TOTALBYTES（第一个 <IMAGE 之前的那个），值为 XML 开始的位置（与 wimlib 相同）
fn set_wim_total_bytes(xml: &str, total: u64) -> String {
    let limit = xml.find("<IMAGE").unwrap_or(xml.len());
    let head = &xml[..limit];
    if let (Some(a), Some(b)) = (head.find("<TOTALBYTES>"), head.find("</TOTALBYTES>")) {
        if a < b {
            return format!(
                "{}<TOTALBYTES>{total}</TOTALBYTES>{}",
                &xml[..a],
                &xml[b + "</TOTALBYTES>".len()..]
            );
        }
    }
    if let Some(p) = xml.find("<WIM>") {
        let at = p + "<WIM>".len();
        return format!(
            "{}<TOTALBYTES>{total}</TOTALBYTES>{}",
            &xml[..at],
            &xml[at..]
        );
    }
    xml.to_string()
}

// ───────────────────────────── 写出 ─────────────────────────────

/// 新 WIM 里一个镜像的元数据：原样拷贝，或新写的
enum MetaOut {
    Copy { src: usize, entry: BlobEntry },
    New { image: Image },
}

/// 完整性表每块的大小（与 wimlib、DISM 相同）
const INTEGRITY_CHUNK: u64 = 10 * 1024 * 1024;

/// 完整性表：从文件头之后到数据块表末尾，每 10 MiB 一个 SHA-1（格式见 wimlib integrity.c）
fn integrity_table(file: &mut File, end: u64) -> Result<Vec<u8>, String> {
    let total = end.saturating_sub(HEADER_SIZE as u64);
    let n = total.div_ceil(INTEGRITY_CHUNK);
    let mut table = Vec::with_capacity(12 + n as usize * 20);
    table.extend_from_slice(&((12 + n * 20) as u32).to_le_bytes());
    table.extend_from_slice(&(n as u32).to_le_bytes());
    table.extend_from_slice(&(INTEGRITY_CHUNK as u32).to_le_bytes());
    file.seek(SeekFrom::Start(HEADER_SIZE as u64))
        .map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; INTEGRITY_CHUNK as usize];
    let mut left = total;
    while left > 0 {
        let len = left.min(INTEGRITY_CHUNK) as usize;
        file.read_exact(&mut buf[..len])
            .map_err(|e| e.to_string())?;
        table.extend_from_slice(&sha1(&buf[..len]));
        left -= len as u64;
    }
    Ok(table)
}

/// 写出一个完整的 WIM：数据块原样拷贝（按来源文件），元数据按镜像顺序，然后数据块表、XML、（完整性表）、文件头
#[allow(clippy::too_many_arguments)]
fn write_wim(
    out_path: &Path,
    template: &Header,
    sources: &mut [&mut WimFile],
    blobs: &[(Hash, usize, u32)],
    images: Vec<MetaOut>,
    xml: &str,
    boot_idx: u32,
    integrity: bool,
    codec: &dyn Codec,
) -> Result<u64, String> {
    let compression = template.compression()?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(out_path)
        .map_err(|e| format!("无法创建 {}: {e}", out_path.display()))?;
    let mut w = BufWriter::with_capacity(1 << 20, file);
    w.write_all(&[0u8; HEADER_SIZE])
        .map_err(|e| e.to_string())?;
    let mut pos = HEADER_SIZE as u64;
    let mut table: Vec<BlobEntry> = Vec::with_capacity(blobs.len() + images.len());
    // 数据块：按来源文件里的位置排序后拷贝（顺序读）
    let mut order: Vec<&(Hash, usize, u32)> = blobs.iter().collect();
    order.sort_by_key(|(h, src, _)| {
        (
            *src,
            sources[*src]
                .blobs
                .get(h)
                .map(|b| b.res.offset)
                .unwrap_or(0),
        )
    });
    for (hash, src, refcnt) in order {
        let entry = sources[*src]
            .blobs
            .get(hash)
            .cloned()
            .ok_or("数据块不存在")?;
        sources[*src].copy_raw_to(&entry.res, &mut w)?;
        let mut res = entry.res;
        res.offset = pos;
        pos += res.size_in_wim;
        table.push(BlobEntry {
            res,
            refcnt: *refcnt,
            hash: *hash,
        });
    }
    // 元数据
    let mut meta_res = Vec::with_capacity(images.len());
    for m in images {
        match m {
            MetaOut::Copy { src, entry } => {
                sources[src].copy_raw_to(&entry.res, &mut w)?;
                let mut res = entry.res;
                res.offset = pos;
                pos += res.size_in_wim;
                meta_res.push(BlobEntry {
                    res,
                    refcnt: 1,
                    hash: entry.hash,
                });
            }
            MetaOut::New { mut image } => {
                let data = serialize_metadata(&mut image);
                let hash = sha1(&data);
                let (stored, compressed) =
                    compress_resource(&data, compression, template.chunk_size, Some(codec));
                w.write_all(&stored).map_err(|e| e.to_string())?;
                let res = ResHdr {
                    size_in_wim: stored.len() as u64,
                    flags: RES_FLAG_METADATA | if compressed { RES_FLAG_COMPRESSED } else { 0 },
                    offset: pos,
                    original_size: data.len() as u64,
                };
                pos += stored.len() as u64;
                meta_res.push(BlobEntry {
                    res,
                    refcnt: 1,
                    hash,
                });
            }
        }
    }
    // 数据块表：数据块，然后按镜像顺序的元数据
    let mut tbl = Vec::with_capacity((table.len() + meta_res.len()) * 50);
    for e in table.iter().chain(meta_res.iter()) {
        let mut b = [0u8; 50];
        e.res.write(&mut b[..24]);
        b[24..26].copy_from_slice(&1u16.to_le_bytes());
        put32(&mut b, 26, e.refcnt);
        b[30..50].copy_from_slice(&e.hash);
        tbl.extend_from_slice(&b);
    }
    let table_res = ResHdr {
        size_in_wim: tbl.len() as u64,
        flags: template.blob_table.flags & RES_FLAG_METADATA,
        offset: pos,
        original_size: tbl.len() as u64,
    };
    w.write_all(&tbl).map_err(|e| e.to_string())?;
    pos += tbl.len() as u64;
    let table_end = pos;
    // XML（未压缩，UTF-16LE 带 BOM）
    let xml = encode_utf16_xml(&set_wim_total_bytes(xml, pos));
    let xml_res = ResHdr {
        size_in_wim: xml.len() as u64,
        flags: template.xml.flags & RES_FLAG_METADATA,
        offset: pos,
        original_size: xml.len() as u64,
    };
    w.write_all(&xml).map_err(|e| e.to_string())?;
    pos += xml.len() as u64;
    let mut file = w.into_inner().map_err(|e| e.to_string())?;
    let mut integrity_res = ResHdr::default();
    if integrity {
        let table = integrity_table(&mut file, table_end)?;
        file.seek(SeekFrom::Start(pos)).map_err(|e| e.to_string())?;
        file.write_all(&table).map_err(|e| e.to_string())?;
        integrity_res = ResHdr {
            size_in_wim: table.len() as u64,
            flags: 0,
            offset: pos,
            original_size: table.len() as u64,
        };
        pos += table.len() as u64;
    }
    // 文件头
    let mut hdr = template.raw;
    let flags = template.flags & !HDR_FLAG_WRITE_IN_PROGRESS;
    put32(&mut hdr, 16, flags);
    hdr[40..42].copy_from_slice(&1u16.to_le_bytes());
    hdr[42..44].copy_from_slice(&1u16.to_le_bytes());
    put32(&mut hdr, 44, meta_res.len() as u32);
    table_res.write(&mut hdr[48..72]);
    xml_res.write(&mut hdr[72..96]);
    let boot = if boot_idx >= 1 && boot_idx as usize <= meta_res.len() {
        meta_res[boot_idx as usize - 1].res
    } else {
        ResHdr::default()
    };
    boot.write(&mut hdr[96..120]);
    put32(
        &mut hdr,
        120,
        if boot_idx as usize <= meta_res.len() {
            boot_idx
        } else {
            0
        },
    );
    integrity_res.write(&mut hdr[124..148]);
    file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    file.write_all(&hdr).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    Ok(pos)
}

// ───────────────────────────── 取出子树 ─────────────────────────────

/// 取出结果
#[derive(Clone, Debug, Default)]
pub struct ExtractReport {
    pub files: u64,
    pub dirs: u64,
    pub blobs: usize,
    pub size: u64,
}

/// 从 `src` 的第 `image` 个镜像取出 `subtree`（含路径上的各级目录，目录属性与安全描述符照原样），
/// 写成只有一个镜像的新 WIM。数据块原样拷贝；压缩方式与块大小和 `src` 相同
pub fn extract_subtree(
    src: &Path,
    image: u32,
    subtree: &str,
    out: &Path,
    codec: &dyn Codec,
) -> Result<ExtractReport, String> {
    let mut wim = WimFile::open(src)?;
    let img = wim.load_image(image, codec)?;
    let comps = split_path(subtree);
    if comps.is_empty() {
        return Err("子树路径为空".into());
    }
    // 根 → 各级目录（只留路径上的那一个子项）→ 子树
    let mut chain: Vec<Node> = Vec::new();
    let mut cur = &img.root;
    for comp in &comps {
        let next = cur
            .children
            .iter()
            .find(|c| same_name(&c.name(), comp))
            .ok_or_else(|| format!("镜像里没有 {subtree}"))?;
        let mut shell = cur.clone();
        shell.children.clear();
        chain.push(shell);
        cur = next;
    }
    let mut node = cur.clone();
    while let Some(mut parent) = chain.pop() {
        parent.children = vec![node];
        node = parent;
    }
    let mut root = node;
    // 只留用到的安全描述符，重新编号
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut security = Vec::new();
    root.for_each_mut(&mut |n| {
        let id = n.security_id();
        if id == NO_SECURITY {
            return;
        }
        let new_id = match img.security.get(id as usize) {
            Some(sd) => *map.entry(id).or_insert_with(|| {
                security.push(sd.clone());
                (security.len() - 1) as u32
            }),
            None => NO_SECURITY,
        };
        n.set_security_id(new_id);
    });
    let mut refs: HashMap<Hash, u32> = HashMap::new();
    root.for_each(&mut |n| {
        for h in n.hashes() {
            *refs.entry(h).or_default() += 1;
        }
    });
    for h in refs.keys() {
        if !wim.blobs.contains_key(h) {
            return Err(format!("镜像引用的数据块 {} 不在 WIM 里", hash_hex(h)));
        }
    }
    let size_of = |h: &Hash| wim.blob_size(h).unwrap_or(0);
    let st = image_stats(&root, &size_of);
    let now = time_xml(filetime_now());
    let xml = format!(
        "<WIM><TOTALBYTES>0</TOTALBYTES><IMAGE INDEX=\"1\"><DIRCOUNT>{}</DIRCOUNT><FILECOUNT>{}</FILECOUNT><TOTALBYTES>{}</TOTALBYTES><HARDLINKBYTES>{}</HARDLINKBYTES><CREATIONTIME>{now}</CREATIONTIME><LASTMODIFICATIONTIME>{now}</LASTMODIFICATIONTIME><NAME>{}</NAME></IMAGE></WIM>",
        st.dir_count,
        st.file_count,
        st.total_bytes,
        st.hard_link_bytes,
        xml_escape(&comps.join("\\"))
    );
    let mut blobs: Vec<(Hash, usize, u32)> = refs.iter().map(|(h, c)| (*h, 0, *c)).collect();
    blobs.sort_by_key(|b| b.0);
    let mut template = wim.header.clone();
    // 新文件用新的 GUID（由源 GUID、子树路径与时间算出，不需要随机数源）
    let mut seed = template.raw[24..40].to_vec();
    seed.extend_from_slice(subtree.as_bytes());
    seed.extend_from_slice(&filetime_now().to_le_bytes());
    template.raw[24..40].copy_from_slice(&sha1(&seed)[..16]);
    let n_blobs = blobs.len();
    let size = write_wim(
        out,
        &template,
        &mut [&mut wim],
        &blobs,
        vec![MetaOut::New {
            image: Image { security, root },
        }],
        &xml,
        0,
        false,
        codec,
    )?;
    Ok(ExtractReport {
        files: st.file_count,
        dirs: st.dir_count,
        blobs: n_blobs,
        size,
    })
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// ───────────────────────────── 合并 ─────────────────────────────

/// 合并结果
#[derive(Clone, Debug, Default)]
pub struct MergeReport {
    /// 被替换掉的旧子树里的目录项数（不存在时为 0）
    pub removed_entries: u64,
    /// 新子树里的目录项数
    pub added_entries: u64,
    /// 从小 WIM 拷进来的数据块数（大 WIM 里已有的不重复拷）
    pub blobs_from_patch: usize,
    /// 新 WIM 的大小
    pub size: u64,
}

/// 把 `patch`（[`extract_subtree`] 写出的小 WIM，第 1 个镜像）里的 `subtree` 并进 `base` 的第 `image` 个镜像：
/// 替换同一路径下的整个目录（路径上缺的上级目录照小 WIM 补上），写成新的 `out`。
///
/// 文件数据不解压、不重新压缩：要求小 WIM 的压缩方式与块大小和 `base` 相同（小 WIM 里未压缩的数据块不受限制）。
pub fn merge_subtree(
    base: &Path,
    image: u32,
    patch: &Path,
    subtree: &str,
    out: &Path,
    codec: &dyn Codec,
) -> Result<MergeReport, String> {
    let mut big = WimFile::open(base)?;
    let mut small = WimFile::open(patch)?;
    if image == 0 || image > big.image_count() {
        return Err(format!("基础 WIM 没有第 {image} 个镜像"));
    }
    let compatible = small.compression == big.compression
        && (small.compression == Compression::None
            || small.header.chunk_size == big.header.chunk_size);
    if !compatible
        && small
            .blobs
            .values()
            .any(|b| b.res.flags & RES_FLAG_COMPRESSED != 0)
    {
        return Err("增量包的压缩方式或块大小与 PE 镜像不同，不能直接合并".into());
    }
    let comps = split_path(subtree);
    if comps.is_empty() {
        return Err("子树路径为空".into());
    }
    let patch_img = small.load_image(1, codec)?;
    let new_sub = find(&patch_img.root, subtree)
        .ok_or_else(|| format!("增量包里没有 {subtree}"))?
        .clone();
    // 读出基础 WIM 的所有镜像（统计引用计数需要所有镜像）；只有目标镜像会被改写
    let mut images: Vec<Image> = Vec::with_capacity(big.image_count() as usize);
    for i in 1..=big.image_count() {
        images.push(big.load_image(i, codec)?);
    }
    let target = &mut images[image as usize - 1];

    // 安全描述符：小 WIM 用到的按字节去重后追加
    let mut sd_index: HashMap<Vec<u8>, u32> = HashMap::new();
    for (i, sd) in target.security.iter().enumerate() {
        sd_index.entry(sd.clone()).or_insert(i as u32);
    }
    let mut remap_sd = |n: &mut Node, security: &mut Vec<Vec<u8>>| {
        let id = n.security_id();
        if id == NO_SECURITY {
            return;
        }
        let new_id = match patch_img.security.get(id as usize) {
            Some(sd) => *sd_index.entry(sd.clone()).or_insert_with(|| {
                security.push(sd.clone());
                (security.len() - 1) as u32
            }),
            None => NO_SECURITY,
        };
        n.set_security_id(new_id);
    };

    // 找到（或照小 WIM 补上）上级目录，然后替换 / 插入子树
    let mut removed_entries = 0u64;
    let mut path_nodes_patch: Vec<&Node> = Vec::new();
    {
        let mut cur = &patch_img.root;
        for comp in &comps[..comps.len() - 1] {
            cur = cur
                .children
                .iter()
                .find(|c| same_name(&c.name(), comp))
                .ok_or("增量包的路径不完整")?;
            path_nodes_patch.push(cur);
        }
    }
    let mut security = std::mem::take(&mut target.security);
    let mut new_sub = new_sub;
    new_sub.for_each_mut(&mut |n| remap_sd(n, &mut security));
    // 路径上的各级目录（含根目录）的属性、时间、安全描述符也取增量包里的（即官方新版的），子项保留
    let adopt = |node: &mut Node,
                 from: &Node,
                 security: &mut Vec<Vec<u8>>,
                 remap: &mut dyn FnMut(&mut Node, &mut Vec<Vec<u8>>)| {
        if !from.is_dir() {
            return;
        }
        let children = std::mem::take(&mut node.children);
        let link = node.hard_link_id();
        *node = from.clone();
        node.children = children;
        node.set_hard_link_id(link);
        remap(node, security);
    };
    adopt(
        &mut target.root,
        &patch_img.root,
        &mut security,
        &mut remap_sd,
    );
    let mut parent = &mut target.root;
    for (depth, comp) in comps[..comps.len() - 1].iter().enumerate() {
        let pos = parent
            .children
            .iter()
            .position(|c| same_name(&c.name(), comp));
        let idx = match pos {
            Some(i) => i,
            None => {
                let mut shell = path_nodes_patch[depth].clone();
                shell.children.clear();
                remap_sd(&mut shell, &mut security);
                insert_sorted(&mut parent.children, shell)
            }
        };
        parent = &mut parent.children[idx];
        if !parent.is_dir() {
            return Err(format!("{comp} 在 PE 镜像里不是目录"));
        }
        adopt(
            parent,
            path_nodes_patch[depth],
            &mut security,
            &mut remap_sd,
        );
    }
    let last = comps.last().unwrap();
    match parent
        .children
        .iter()
        .position(|c| same_name(&c.name(), last))
    {
        Some(i) => {
            let mut count = 0u64;
            parent.children[i].for_each(&mut |_| count += 1);
            removed_entries = count;
            parent.children[i] = new_sub;
        }
        None => {
            insert_sorted(&mut parent.children, new_sub);
        }
    }
    target.security = security;

    // 硬链接组号：新子树里的组号换成镜像里没用过的（同一组仍是同一个号）
    let mut used: HashSet<u64> = HashSet::new();
    let sub_ptr: *const Node = find(&target.root, subtree).unwrap();
    collect_links_outside(&target.root, sub_ptr, &mut used);
    let mut next = used.iter().copied().max().unwrap_or(0) + 1;
    let mut link_map: HashMap<u64, u64> = HashMap::new();
    let mut added_entries = 0u64;
    {
        let sub = find_mut(&mut target.root, subtree).unwrap();
        sub.for_each_mut(&mut |n| {
            added_entries += 1;
            let id = n.hard_link_id();
            if id != 0 {
                let new_id = *link_map.entry(id).or_insert_with(|| {
                    while used.contains(&next) {
                        next += 1;
                    }
                    let v = next;
                    next += 1;
                    v
                });
                n.set_hard_link_id(new_id);
            }
        });
    }

    // 引用计数：所有镜像里每个目录项每个流算一次（与 wimlib 写出时相同）
    let mut refs: HashMap<Hash, u32> = HashMap::new();
    for img in &images {
        img.root.for_each(&mut |n| {
            for h in n.hashes() {
                *refs.entry(h).or_default() += 1;
            }
        });
    }
    let mut blobs: Vec<(Hash, usize, u32)> = Vec::with_capacity(refs.len());
    let mut from_patch = 0usize;
    for (h, c) in &refs {
        if big.blobs.contains_key(h) {
            blobs.push((*h, 0, *c));
        } else if small.blobs.contains_key(h) {
            blobs.push((*h, 1, *c));
            from_patch += 1;
        } else {
            return Err(format!(
                "缺少数据块 {}（PE 镜像和增量包里都没有）",
                hash_hex(h)
            ));
        }
    }
    blobs.sort_by_key(|b| b.0);
    let size_of = |h: &Hash| big.blob_size(h).or_else(|| small.blob_size(h)).unwrap_or(0);
    let st = image_stats(&images[image as usize - 1].root, &size_of);
    let xml = update_image_xml(&big.xml, image, &st);
    let template = big.header.clone();
    let boot_idx = big.header.boot_idx;
    let mut metas = Vec::with_capacity(images.len());
    for (i, img) in images.into_iter().enumerate() {
        if i as u32 + 1 == image {
            metas.push(MetaOut::New { image: img });
        } else {
            metas.push(MetaOut::Copy {
                src: 0,
                entry: big.metadata[i].clone(),
            });
        }
    }
    // 原文件有完整性表就重新算一份（DISM 的 /CheckIntegrity、wimlib 的 --check 会用它）
    let integrity = ResHdr::parse(&big.header.raw[124..148]).size_in_wim > 0;
    let size = write_wim(
        out,
        &template,
        &mut [&mut big, &mut small],
        &blobs,
        metas,
        &xml,
        boot_idx,
        integrity,
        codec,
    )?;
    Ok(MergeReport {
        removed_entries,
        added_entries,
        blobs_from_patch: from_patch,
        size,
    })
}

fn insert_sorted(list: &mut Vec<Node>, node: Node) -> usize {
    let key = node.name().to_uppercase();
    let pos = list
        .iter()
        .position(|c| c.name().to_uppercase() > key)
        .unwrap_or(list.len());
    list.insert(pos, node);
    pos
}

fn find_mut<'a>(root: &'a mut Node, path: &str) -> Option<&'a mut Node> {
    let mut cur = root;
    for comp in split_path(path) {
        let i = cur
            .children
            .iter()
            .position(|c| same_name(&c.name(), &comp))?;
        cur = &mut cur.children[i];
    }
    Some(cur)
}

fn collect_links_outside(node: &Node, skip: *const Node, used: &mut HashSet<u64>) {
    if std::ptr::eq(node, skip) {
        return;
    }
    let id = node.hard_link_id();
    if id != 0 {
        used.insert(id);
    }
    for c in &node.children {
        collect_links_outside(c, skip, used);
    }
}

// ───────────────────────────── 改写元数据 ─────────────────────────────

/// 改写 `src` 第 `image` 个镜像的元数据（目录树、安全描述符），写成新的 `out`：数据块原样拷贝，
/// 引用计数按所有镜像重新统计，XML 统计更新。`edit` 不能引入 WIM 里没有的数据块
pub fn rewrite_image(
    src: &Path,
    image: u32,
    out: &Path,
    codec: &dyn Codec,
    edit: impl FnOnce(&mut Image) -> Result<(), String>,
) -> Result<u64, String> {
    let mut wim = WimFile::open(src)?;
    if image == 0 || image > wim.image_count() {
        return Err(format!("WIM 没有第 {image} 个镜像"));
    }
    let mut images = Vec::with_capacity(wim.image_count() as usize);
    for i in 1..=wim.image_count() {
        images.push(wim.load_image(i, codec)?);
    }
    edit(&mut images[image as usize - 1])?;
    let mut refs: HashMap<Hash, u32> = HashMap::new();
    for img in &images {
        img.root.for_each(&mut |n| {
            for h in n.hashes() {
                *refs.entry(h).or_default() += 1;
            }
        });
    }
    let mut blobs = Vec::with_capacity(refs.len());
    for (h, c) in &refs {
        if !wim.blobs.contains_key(h) {
            return Err(format!("改写后引用了 WIM 里没有的数据块 {}", hash_hex(h)));
        }
        blobs.push((*h, 0usize, *c));
    }
    blobs.sort_by_key(|b| b.0);
    let size_of = |h: &Hash| wim.blob_size(h).unwrap_or(0);
    let st = image_stats(&images[image as usize - 1].root, &size_of);
    let xml = update_image_xml(&wim.xml, image, &st);
    let template = wim.header.clone();
    let boot_idx = wim.header.boot_idx;
    let integrity = ResHdr::parse(&wim.header.raw[124..148]).size_in_wim > 0;
    let metas = images
        .into_iter()
        .enumerate()
        .map(|(i, img)| {
            if i as u32 + 1 == image {
                MetaOut::New { image: img }
            } else {
                MetaOut::Copy {
                    src: 0,
                    entry: wim.metadata[i].clone(),
                }
            }
        })
        .collect();
    write_wim(
        out,
        &template,
        &mut [&mut wim],
        &blobs,
        metas,
        &xml,
        boot_idx,
        integrity,
        codec,
    )
}

// ───────────────────────────── 自检 ─────────────────────────────

/// 自检：所有镜像的元数据能解开且 SHA-1 相符、能解析，引用的数据块都在数据块表里，启动镜像的位置正确
pub fn check_wim(path: &Path, codec: &dyn Codec) -> Result<(), String> {
    let mut w = WimFile::open(path)?;
    for i in 1..=w.image_count() {
        let img = w.load_image(i, codec)?;
        let mut missing = None;
        img.root.for_each(&mut |n| {
            for h in n.hashes() {
                if missing.is_none() && !w.blobs.contains_key(&h) {
                    missing = Some(h);
                }
            }
        });
        if let Some(h) = missing {
            return Err(format!(
                "第 {i} 个镜像引用的数据块 {} 不在 WIM 里",
                hash_hex(&h)
            ));
        }
    }
    let boot = w.header.boot_idx;
    if boot != 0 {
        let expect = w
            .metadata
            .get(boot as usize - 1)
            .map(|e| e.res)
            .ok_or("启动索引超出镜像数")?;
        if ResHdr::parse(&w.header.raw[96..120]) != expect {
            return Err("文件头里启动镜像的元数据位置不正确".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_vectors() {
        assert_eq!(
            hash_hex(&sha1(b"")),
            "da39a3ee5e6b4b0d3255bfef95601890afd80709"
        );
        assert_eq!(
            hash_hex(&sha1(b"abc")),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        let long = vec![b'a'; 1_000_000];
        assert_eq!(
            hash_hex(&sha1(&long)),
            "34aa973cd4c4daa4f61eeb2bdbad27316534016f"
        );
    }

    fn dentry(name: &str, attrs: u32, security: u32, hash: Hash, link: u64) -> Node {
        let name16: Vec<u8> = name.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let mut len = DENTRY_FIXED
            + if name16.is_empty() {
                0
            } else {
                name16.len() + 2
            };
        len = align8(len as u64) as usize;
        let mut raw = vec![0u8; len];
        put64(&mut raw, 0, len as u64);
        put32(&mut raw, 8, attrs);
        put32(&mut raw, 12, security);
        raw[0x40..0x54].copy_from_slice(&hash);
        put64(&mut raw, 0x58, link);
        raw[0x64..0x66].copy_from_slice(&(name16.len() as u16).to_le_bytes());
        raw[DENTRY_FIXED..DENTRY_FIXED + name16.len()].copy_from_slice(&name16);
        Node {
            raw,
            streams: Vec::new(),
            children: Vec::new(),
        }
    }

    #[test]
    fn metadata_round_trip() {
        let mut root = dentry("", ATTR_DIRECTORY, 0, ZERO_HASH, 0);
        let mut dir = dentry("Program Files", ATTR_DIRECTORY, 1, ZERO_HASH, 0);
        dir.children.push(dentry("a.txt", 0x20, 1, [7; 20], 5));
        dir.children
            .push(dentry("b.txt", 0x20, NO_SECURITY, [7; 20], 5));
        dir.children
            .push(dentry("empty", ATTR_DIRECTORY, 0, ZERO_HASH, 0));
        root.children.push(dir);
        root.children.push(dentry("zz.bin", 0x20, 0, [9; 20], 0));
        let mut img = Image {
            security: vec![vec![1, 2, 3], vec![4; 13]],
            root,
        };
        let bytes = serialize_metadata(&mut img);
        let back = parse_metadata(&bytes).unwrap();
        assert_eq!(back.security, img.security);
        let names: Vec<String> = back.root.children.iter().map(|c| c.name()).collect();
        assert_eq!(names, ["Program Files", "zz.bin"]);
        let pf = find(&back.root, "program files").unwrap();
        assert_eq!(pf.children.len(), 3);
        assert_eq!(
            find(&back.root, "Program Files\\b.txt").unwrap().hashes(),
            vec![[7u8; 20]]
        );
        let st = image_stats(&back.root, &|_| 10);
        assert_eq!(
            st,
            ImageStats {
                dir_count: 3,
                file_count: 3,
                total_bytes: 30,
                hard_link_bytes: 10
            }
        );
        let mut again = back.clone();
        assert_eq!(serialize_metadata(&mut again), bytes);
    }

    #[test]
    fn short_names_round_trip() {
        let mut n = dentry("LetRecoveryPE.exe", 0x20, 0, [3; 20], 0);
        assert_eq!(n.short_name(), "");
        n.set_short_name("LETREC~1.EXE");
        assert_eq!(
            (n.name(), n.short_name()),
            ("LetRecoveryPE.exe".to_string(), "LETREC~1.EXE".to_string())
        );
        assert_eq!(n.raw.len() % 8, 0);
        let mut root = dentry("", ATTR_DIRECTORY, 0, ZERO_HASH, 0);
        root.children.push(n.clone());
        let mut img = Image {
            security: vec![vec![1]],
            root,
        };
        let back = parse_metadata(&serialize_metadata(&mut img)).unwrap();
        assert_eq!(back.root.children[0].short_name(), "LETREC~1.EXE");
        let mut m = back.root.children[0].clone();
        m.set_short_name("");
        assert_eq!(m.short_name(), "");
        // 去掉短文件名后与从没有短文件名的目录项一样长
        assert_eq!(
            m.raw.len(),
            dentry("LetRecoveryPE.exe", 0x20, 0, [3; 20], 0).raw.len()
        );
    }

    #[test]
    fn xml_updates() {
        let xml = "<WIM><TOTALBYTES>5</TOTALBYTES><IMAGE INDEX=\"1\"><DIRCOUNT>1</DIRCOUNT><FILECOUNT>2</FILECOUNT><TOTALBYTES>3</TOTALBYTES><NAME>x</NAME></IMAGE><IMAGE INDEX=\"2\"><TOTALBYTES>9</TOTALBYTES></IMAGE></WIM>";
        let st = ImageStats {
            dir_count: 4,
            file_count: 5,
            total_bytes: 6,
            hard_link_bytes: 7,
        };
        let x = set_wim_total_bytes(&update_image_xml(xml, 1, &st), 123);
        assert!(x.starts_with("<WIM><TOTALBYTES>123</TOTALBYTES><IMAGE INDEX=\"1\"><DIRCOUNT>4</DIRCOUNT><FILECOUNT>5</FILECOUNT><TOTALBYTES>6</TOTALBYTES>"));
        assert!(x.contains("<HARDLINKBYTES>7</HARDLINKBYTES>"));
        assert!(x.contains("<IMAGE INDEX=\"2\"><TOTALBYTES>9</TOTALBYTES></IMAGE>"));
    }
}
