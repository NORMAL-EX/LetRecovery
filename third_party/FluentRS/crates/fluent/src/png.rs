//! 极简 PNG 编码（仅供 headless 对比工具输出参考帧，不进 demo exe 的运行路径）。
fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data { c ^= b as u32; for _ in 0..8 { c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 }; } }
    !c
}
fn chunk(out: &mut Vec<u8>, ty: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let mut c = ty.to_vec(); c.extend_from_slice(data);
    out.extend_from_slice(&c);
    out.extend(crc32(&c).to_be_bytes());
}
/// rgba：非预乘 RGBA8。
pub fn encode(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(((w * 4 + 1) * h) as usize);
    for y in 0..h as usize { raw.push(0); raw.extend_from_slice(&rgba[y * w as usize * 4..(y + 1) * w as usize * 4]); }
    let mut z = vec![0x78u8, 0x01];
    let n = raw.len();
    let mut i = 0;
    while i < n || n == 0 {
        let len = (n - i).min(65535);
        z.push(if i + len >= n { 1 } else { 0 });
        z.extend((len as u16).to_le_bytes()); z.extend((!(len as u16)).to_le_bytes());
        z.extend_from_slice(&raw[i..i + len]);
        i += len;
        if n == 0 { break; }
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new(); ihdr.extend(w.to_be_bytes()); ihdr.extend(h.to_be_bytes()); ihdr.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr); chunk(&mut out, b"IDAT", &z); chunk(&mut out, b"IEND", &[]);
    out
}
pub fn from_premul(data: &[u8]) -> Vec<u8> {
    data.chunks_exact(4).flat_map(|p| {
        let a = p[3] as u32;
        if a == 0 { [0, 0, 0, 0] } else { [((p[0] as u32 * 255 + a / 2) / a).min(255) as u8, ((p[1] as u32 * 255 + a / 2) / a).min(255) as u8, ((p[2] as u32 * 255 + a / 2) / a).min(255) as u8, p[3]] }
    }).collect()
}

/// 把画布存成 PNG（fluent-headless 出图与 ext_b::controls_matrix 共用）。
pub fn save(cv: &crate::canvas::Canvas, path: &std::path::Path) {
    let rgba = from_premul(cv.pm.data());
    std::fs::write(path, encode(cv.pm.width(), cv.pm.height(), &rgba)).expect("write png");
}
