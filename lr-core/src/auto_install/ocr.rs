// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 系统自带的文字识别（Windows.Media.Ocr，Windows 10 起；要有对应语言的识别包，中文版系统自带）。
//!
//! 激活用的函数从 combase.dll 里现找，不写进导入表：Windows 7 没有这个文件，写进去程序就启动不了。
use std::ffi::c_void;

use windows::core::{s, w, Interface, Result, HRESULT, HSTRING};
use windows::Globalization::{ILanguageFactory, Language};
use windows::Graphics::Imaging::{BitmapPixelFormat, ISoftwareBitmapStatics, SoftwareBitmap};
use windows::Media::Ocr::{IOcrEngineStatics, OcrEngine};
use windows::Security::Cryptography::ICryptographicBufferStatics;
use windows::Storage::Streams::IBuffer;
use windows::Win32::Foundation::E_NOINTERFACE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use super::picture::Picture;
use super::reading::Word;
use super::Area;

type Initialize = unsafe extern "system" fn(u32) -> HRESULT;
type Factory =
    unsafe extern "system" fn(*mut c_void, *const windows::core::GUID, *mut *mut c_void) -> HRESULT;

/// 小字放大了再认，准得多
const TALL_ENOUGH: usize = 900;

fn factory<I: Interface>(class: &str) -> Result<I> {
    // SAFETY: both functions have the documented signatures; the class name outlives the call and
    // the returned pointer is a fresh reference to the requested interface.
    unsafe {
        let library = LoadLibraryW(w!("combase.dll"))?;
        let missing = || windows::core::Error::from(E_NOINTERFACE);
        let start: Initialize =
            std::mem::transmute(GetProcAddress(library, s!("RoInitialize")).ok_or_else(missing)?);
        let get: Factory = std::mem::transmute(
            GetProcAddress(library, s!("RoGetActivationFactory")).ok_or_else(missing)?,
        );
        // 1 = 多线程；已经用别的方式初始化过也能继续
        let _ = start(1);
        let name = HSTRING::from(class);
        let mut out = std::ptr::null_mut();
        get(std::mem::transmute_copy(&name), &I::IID, &mut out).ok()?;
        if out.is_null() {
            return Err(missing());
        }
        Ok(I::from_raw(out))
    }
}

pub struct Reader {
    engine: OcrEngine,
    bitmaps: ISoftwareBitmapStatics,
    buffers: ICryptographicBufferStatics,
    limit: usize,
}

impl Reader {
    /// 没有这个功能，或者没有装识别包时返回 None
    pub fn open() -> Option<Reader> {
        match Self::try_open() {
            Ok(reader) => reader,
            Err(error) => {
                log::info!("[AUTO] 系统的文字识别不可用: {error}");
                None
            }
        }
    }

    fn try_open() -> Result<Option<Reader>> {
        let engines: IOcrEngineStatics = factory("Windows.Media.Ocr.OcrEngine")?;
        let languages: ILanguageFactory = factory("Windows.Globalization.Language")?;
        let mut limit = 0u32;
        // SAFETY: every out-pointer is a live local; returned pointers are owned by the wrapper
        // created from them. TryCreate* return null when the language has no recogniser.
        unsafe {
            (engines.vtable().MaxImageDimension)(engines.as_raw(), &mut limit).ok()?;
            let mut engine = None;
            for tag in ["zh-Hans-CN", "zh-CN", "zh-Hans"] {
                let mut raw = std::ptr::null_mut();
                let tag = HSTRING::from(tag);
                (languages.vtable().CreateLanguage)(
                    languages.as_raw(),
                    std::mem::transmute_copy(&tag),
                    &mut raw,
                )
                .ok()?;
                let language = Language::from_raw(raw);
                let mut raw = std::ptr::null_mut();
                let made = (engines.vtable().TryCreateFromLanguage)(
                    engines.as_raw(),
                    language.as_raw(),
                    &mut raw,
                );
                if made.is_ok() && !raw.is_null() {
                    engine = Some(OcrEngine::from_raw(raw));
                    break;
                }
            }
            if engine.is_none() {
                // 没有中文识别包：用系统语言的，至少能认英文界面
                let mut raw = std::ptr::null_mut();
                (engines.vtable().TryCreateFromUserProfileLanguages)(engines.as_raw(), &mut raw)
                    .ok()?;
                if !raw.is_null() {
                    engine = Some(OcrEngine::from_raw(raw));
                }
            }
            let Some(engine) = engine else {
                log::info!("[AUTO] 没有安装文字识别的语言包");
                return Ok(None);
            };
            Ok(Some(Reader {
                engine,
                bitmaps: factory("Windows.Graphics.Imaging.SoftwareBitmap")?,
                buffers: factory("Windows.Security.Cryptography.CryptographicBuffer")?,
                limit: limit as usize,
            }))
        }
    }

    /// 读出一行一行的字，坐标是原图里的
    pub fn read(&self, picture: &Picture) -> Result<Vec<Vec<Word>>> {
        let (w, h) = (picture.w, picture.h);
        let times = if h * 2 <= TALL_ENOUGH * 2 && h < TALL_ENOUGH && w.max(h) * 2 <= self.limit {
            2
        } else {
            1
        };
        if w * times > self.limit || h * times > self.limit {
            return Ok(Vec::new());
        }
        let mut bytes = Vec::with_capacity(w * h * times * times * 4);
        for y in 0..h * times {
            let row = &picture.px[y / times * w..(y / times + 1) * w];
            for p in row {
                for _ in 0..times {
                    bytes.extend_from_slice(&[p[2], p[1], p[0], 255]);
                }
            }
        }
        // SAFETY: the byte buffer outlives the copy made by CreateFromByteArray; returned pointers
        // are owned by the wrappers created from them.
        let bitmap = unsafe {
            let mut raw = std::ptr::null_mut();
            (self.buffers.vtable().CreateFromByteArray)(
                self.buffers.as_raw(),
                bytes.len() as u32,
                bytes.as_ptr(),
                &mut raw,
            )
            .ok()?;
            let buffer = IBuffer::from_raw(raw);
            let mut raw = std::ptr::null_mut();
            (self.bitmaps.vtable().CreateCopyFromBuffer)(
                self.bitmaps.as_raw(),
                buffer.as_raw(),
                BitmapPixelFormat::Bgra8,
                (w * times) as i32,
                (h * times) as i32,
                &mut raw,
            )
            .ok()?;
            SoftwareBitmap::from_raw(raw)
        };
        let result = self.engine.RecognizeAsync(&bitmap)?.get()?;
        let back = |v: f32| (v / times as f32).round() as i32;
        let mut lines = Vec::new();
        for line in result.Lines()? {
            let mut words = Vec::new();
            for word in line.Words()? {
                let r = word.BoundingRect()?;
                words.push(Word {
                    text: word.Text()?.to_string_lossy(),
                    area: Area::new(back(r.X), back(r.Y), back(r.Width), back(r.Height)),
                });
            }
            lines.push(words);
        }
        Ok(lines)
    }
}
