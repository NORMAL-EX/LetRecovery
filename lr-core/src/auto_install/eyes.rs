// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 看：找出安装程序（和它再启动的程序）的窗口，把上面的东西变成能判断的样子。
use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;

use windows::core::{s, w};
use windows::Win32::Foundation::{CloseHandle, BOOL, FILETIME, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    MonitorFromWindow, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, CAPTUREBLT,
    DIB_RGB_COLORS, MONITOR_DEFAULTTONEAREST, SRCCOPY,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::{
    GetProcessIoCounters, GetProcessTimes, OpenProcess, IO_COUNTERS,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern,
    IUIAutomationLegacyIAccessiblePattern, IUIAutomationSelectionItemPattern,
    IUIAutomationTogglePattern, ToggleState_On, TreeScope_Descendants,
    UIA_BoundingRectanglePropertyId, UIA_ButtonControlTypeId, UIA_CheckBoxControlTypeId,
    UIA_ControlTypePropertyId, UIA_HyperlinkControlTypeId, UIA_InvokePatternId,
    UIA_IsEnabledPropertyId, UIA_LegacyIAccessiblePatternId, UIA_NamePropertyId,
    UIA_RadioButtonControlTypeId, UIA_SelectionItemPatternId, UIA_SplitButtonControlTypeId,
    UIA_TextControlTypeId, UIA_TogglePatternId,
};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, SendMessageTimeoutW, BM_GETCHECK,
    GWL_STYLE, SMTO_ABORTIFHUNG, WM_GETTEXT,
};

use super::judge::{Item, Kind, Pages, Screen, Source};
use super::ocr::Reader;
use super::picture::Picture;
use super::reading::{self, Word};
use super::Area;

pub fn hwnd(id: usize) -> HWND {
    HWND(id as *mut _)
}

// ───────────────────────────── 进程 ─────────────────────────────

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

/// (创建时间, 用掉的处理器时间)
fn times(pid: u32) -> Option<(u64, u64)> {
    // SAFETY: the handle is closed once; every out-pointer is a live local.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut born, mut died, mut kernel, mut user) = Default::default();
        let result = GetProcessTimes(process, &mut born, &mut died, &mut kernel, &mut user);
        let _ = CloseHandle(process);
        result.ok()?;
        Some((ticks(born), ticks(kernel) + ticks(user)))
    }
}

/// 写过多少字节
fn written(pid: u32) -> u64 {
    // SAFETY: the handle is closed once; the counters are a live local.
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return 0;
        };
        let mut counters = IO_COUNTERS::default();
        let known = GetProcessIoCounters(process, &mut counters).is_ok();
        let _ = CloseHandle(process);
        if known {
            counters.WriteTransferCount
        } else {
            0
        }
    }
}

/// 安装程序和它启动的所有程序。很多安装包先解压出另一个程序再运行，自己先退出
pub struct Family {
    /// 进程 → 创建时间。编号会重复使用，要连创建时间一起认
    members: HashMap<u32, u64>,
    alive: Vec<u32>,
}

impl Family {
    pub fn new(root: u32) -> Family {
        Family {
            members: HashMap::from([(root, times(root).map_or(0, |t| t.0))]),
            alive: vec![root],
        }
    }

    pub fn refresh(&mut self) {
        let mut all = Vec::new();
        // SAFETY: the snapshot is closed once; the entry carries its own size as documented.
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return;
            };
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
            while more {
                all.push((entry.th32ProcessID, entry.th32ParentProcessID));
                more = Process32NextW(snapshot, &mut entry).is_ok();
            }
            let _ = CloseHandle(snapshot);
        }
        // 子进程的子进程也算：直到不再有新的
        loop {
            let mut grown = false;
            for (pid, parent) in &all {
                let Some(parent_born) = self.members.get(parent).copied() else {
                    continue;
                };
                if self.members.contains_key(pid) || pid == parent {
                    continue;
                }
                let born = times(*pid).map_or(0, |t| t.0);
                // 比“父进程”还早出生的，只是碰巧编号相同
                if born == 0 || born >= parent_born {
                    self.members.insert(*pid, born);
                    grown = true;
                }
            }
            if !grown {
                break;
            }
        }
        self.alive = all
            .iter()
            .map(|(pid, _)| *pid)
            .filter(|pid| {
                self.members.get(pid).is_some_and(|born| {
                    *born == 0 || times(*pid).is_none_or(|(now, _)| now == *born)
                })
            })
            .collect();
    }

    pub fn alive(&self) -> bool {
        !self.alive.is_empty()
    }
    fn has(&self, pid: u32) -> bool {
        self.alive.contains(&pid)
    }
    /// 一共用掉的处理器时间（100 纳秒）、写过的字节数。
    /// 写文件最能说明在装；处理器忙不一定，界面上的动画也会占用它
    pub fn effort(&self) -> (u64, u64) {
        self.alive.iter().fold((0, 0), |(cpu, bytes), pid| {
            (
                cpu + times(*pid).map_or(0, |(_, used)| used),
                bytes + written(*pid),
            )
        })
    }
    pub fn members(&self) -> Vec<u32> {
        self.alive.clone()
    }
}

// ───────────────────────────── 标准控件 ─────────────────────────────

fn class_of(window: HWND) -> String {
    let mut buffer = [0u16; 128];
    // SAFETY: the buffer is a live local and its length is passed along.
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

/// 别的程序的控件文字：发消息要，对方卡住时不跟着卡
fn text_of(window: HWND) -> String {
    let mut buffer = vec![0u16; 512];
    let mut length = 0usize;
    // SAFETY: the system marshals WM_GETTEXT across processes; the buffer outlives the call.
    unsafe {
        SendMessageTimeoutW(
            window,
            WM_GETTEXT,
            WPARAM(buffer.len()),
            LPARAM(buffer.as_mut_ptr() as isize),
            SMTO_ABORTIFHUNG,
            400,
            Some(&mut length),
        );
    }
    String::from_utf16_lossy(&buffer[..length.min(buffer.len())])
        .trim_end_matches('\0')
        .to_owned()
}

fn area_of(window: HWND) -> Area {
    let mut r = RECT::default();
    // SAFETY: the rectangle is a live local.
    let _ = unsafe { GetWindowRect(window, &mut r) };
    Area::new(r.left, r.top, r.right - r.left, r.bottom - r.top)
}

unsafe extern "system" fn gather(window: HWND, list: LPARAM) -> BOOL {
    // SAFETY: `list` points at the vector owned by the caller for the whole enumeration.
    let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
    list.push(window);
    true.into()
}

fn children(window: HWND) -> Vec<HWND> {
    let mut list: Vec<HWND> = Vec::new();
    // SAFETY: the callback only runs during this call and writes to the live vector.
    unsafe {
        let _ = EnumChildWindows(window, Some(gather), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

fn check_state(window: HWND) -> Option<bool> {
    let mut state = 0usize;
    // SAFETY: BM_GETCHECK takes no pointers.
    let answered = unsafe {
        SendMessageTimeoutW(
            window,
            BM_GETCHECK,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            400,
            Some(&mut state),
        )
    };
    (answered.0 != 0).then_some(state == 1)
}

fn controls(window: HWND) -> Vec<Item> {
    let mut items = Vec::new();
    for child in children(window).into_iter().take(400) {
        // SAFETY: plain queries on a window handle; a stale handle just fails.
        let (shown, enabled, style) = unsafe {
            (
                IsWindowVisible(child).as_bool(),
                IsWindowEnabled(child).as_bool(),
                GetWindowLongW(child, GWL_STYLE) as u32,
            )
        };
        if !shown {
            continue;
        }
        let class = class_of(child).to_lowercase();
        let kind = if class.contains("button") || class.contains("checkbox") {
            // BS_*：2、3、5、6 是复选框，4、9 是单选，7 是分组框
            match style & 0xF {
                _ if class.contains("checkbox") => Kind::Check(check_state(child)),
                _ if class.contains("radiobutton") => Kind::Radio(check_state(child)),
                2 | 3 | 5 | 6 => Kind::Check(check_state(child)),
                4 | 9 => Kind::Radio(check_state(child)),
                7 => continue,
                _ => Kind::Button,
            }
        } else if class.contains("static") {
            Kind::Text
        } else {
            continue;
        };
        let text = text_of(child);
        if text.trim().is_empty() {
            continue;
        }
        items.push(Item {
            text,
            kind,
            enabled,
            area: area_of(child),
            source: Source::Control,
            handle: child.0 as usize,
        });
    }
    items
}

// ───────────────────────────── 无障碍接口与文字识别 ─────────────────────────────

enum Ask {
    Look(usize),
    Press(usize),
    Read(Box<Picture>),
}

enum Answer {
    Items(Vec<Item>),
    Pressed(bool),
    Lines(Vec<Vec<Word>>),
}

/// 这两样都可能卡住（对方不回话），放在单独的线程里，等一会儿没有结果就不等了
struct Helper(Sender<(Ask, Sender<Answer>)>);

impl Helper {
    fn start() -> Helper {
        let (tx, rx) = channel::<(Ask, Sender<Answer>)>();
        std::thread::spawn(move || {
            // SAFETY: COM is initialised for this thread, which owns every interface below.
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            // SAFETY: standard in-process activation.
            let automation: Option<IUIAutomation> =
                unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok();
            let mut reader: Option<Option<Reader>> = None;
            let mut seen: Vec<IUIAutomationElement> = Vec::new();
            for (ask, reply) in rx {
                let answer = match ask {
                    Ask::Look(window) => {
                        let found = automation
                            .as_ref()
                            .and_then(|uia| elements(uia, hwnd(window)).ok())
                            .unwrap_or_default();
                        let (items, list) = found;
                        seen = list;
                        Answer::Items(items)
                    }
                    Ask::Press(index) => Answer::Pressed(seen.get(index).is_some_and(invoke)),
                    Ask::Read(picture) => {
                        let reader = reader.get_or_insert_with(Reader::open);
                        let lines = reader.as_ref().and_then(|r| match r.read(&picture) {
                            Ok(lines) => Some(lines),
                            Err(error) => {
                                log::warn!("[AUTO] 文字识别失败: {error}");
                                None
                            }
                        });
                        Answer::Lines(lines.unwrap_or_default())
                    }
                };
                let _ = reply.send(answer);
            }
        });
        Helper(tx)
    }

    fn ask(&self, ask: Ask, patience: Duration) -> Option<Answer> {
        let (tx, rx) = channel();
        self.0.send((ask, tx)).ok()?;
        rx.recv_timeout(patience).ok()
    }
}

/// 窗口里能点的、有字的元素
fn elements(
    uia: &IUIAutomation,
    window: HWND,
) -> windows::core::Result<(Vec<Item>, Vec<IUIAutomationElement>)> {
    let mut items = Vec::new();
    let mut list = Vec::new();
    // SAFETY: every interface is owned by a local and used on the thread that created it.
    unsafe {
        let cache = uia.CreateCacheRequest()?;
        for property in [
            UIA_NamePropertyId,
            UIA_ControlTypePropertyId,
            UIA_BoundingRectanglePropertyId,
            UIA_IsEnabledPropertyId,
        ] {
            cache.AddProperty(property)?;
        }
        for pattern in [
            UIA_TogglePatternId,
            UIA_SelectionItemPatternId,
            UIA_InvokePatternId,
        ] {
            cache.AddPattern(pattern)?;
        }
        let root = uia.ElementFromHandle(window)?;
        let all =
            root.FindAllBuildCache(TreeScope_Descendants, &uia.CreateTrueCondition()?, &cache)?;
        for index in 0..all.Length()?.min(600) {
            let element = all.GetElement(index)?;
            let name = element.CachedName().unwrap_or_default().to_string();
            if name.trim().is_empty() {
                continue;
            }
            let sort = element.CachedControlType()?;
            let toggle = element
                .GetCachedPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                .ok();
            let chosen = element
                .GetCachedPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId)
                .ok();
            let invokes = element
                .GetCachedPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                .is_ok();
            let kind = if sort == UIA_CheckBoxControlTypeId {
                Kind::Check(
                    toggle
                        .and_then(|t| t.CurrentToggleState().ok())
                        .map(|state| state == ToggleState_On),
                )
            } else if sort == UIA_RadioButtonControlTypeId {
                Kind::Radio(
                    chosen
                        .and_then(|c| c.CurrentIsSelected().ok())
                        .map(|on| on.as_bool()),
                )
            } else if sort == UIA_ButtonControlTypeId
                || sort == UIA_SplitButtonControlTypeId
                || (invokes && sort != UIA_HyperlinkControlTypeId)
            {
                Kind::Button
            } else if sort == UIA_TextControlTypeId {
                Kind::Text
            } else {
                continue;
            };
            let r = element.CachedBoundingRectangle()?;
            items.push(Item {
                text: name,
                kind,
                enabled: element.CachedIsEnabled()?.as_bool(),
                area: Area::new(r.left, r.top, r.right - r.left, r.bottom - r.top),
                source: Source::Automation,
                handle: list.len(),
            });
            list.push(element);
        }
    }
    Ok((items, list))
}

fn invoke(element: &IUIAutomationElement) -> bool {
    // SAFETY: the element and its patterns stay on the thread that created them.
    unsafe {
        let sort = element.CachedControlType().unwrap_or_default();
        if sort == UIA_CheckBoxControlTypeId {
            if let Ok(toggle) =
                element.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
            {
                return toggle.Toggle().is_ok();
            }
        }
        if sort == UIA_RadioButtonControlTypeId {
            if let Ok(item) = element.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(
                UIA_SelectionItemPatternId,
            ) {
                return item.Select().is_ok();
            }
        }
        if let Ok(pattern) =
            element.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
        {
            return pattern.Invoke().is_ok();
        }
        element
            .GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(
                UIA_LegacyIAccessiblePatternId,
            )
            .is_ok_and(|legacy| legacy.DoDefaultAction().is_ok())
    }
}

// ───────────────────────────── 截图 ─────────────────────────────

/// 屏幕上这一块现在的样子
fn capture(area: Area) -> Option<Picture> {
    if area.w <= 0 || area.h <= 0 || area.w > 8000 || area.h > 8000 {
        return None;
    }
    // SAFETY: every GDI object is created, used and released here; the pixel buffer is as large as
    // the bitmap described by `info`.
    unsafe {
        let screen = GetDC(None);
        let memory = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, area.w, area.h);
        let old = SelectObject(memory, bitmap);
        let copied = BitBlt(
            memory,
            0,
            0,
            area.w,
            area.h,
            screen,
            area.x,
            area.y,
            SRCCOPY | CAPTUREBLT,
        )
        .is_ok();
        SelectObject(memory, old);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: area.w,
                // 负的高度：第一行在最上面
                biHeight: -area.h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bytes = vec![0u8; area.w as usize * area.h as usize * 4];
        let rows = GetDIBits(
            memory,
            bitmap,
            0,
            area.h as u32,
            Some(bytes.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(bitmap);
        let _ = DeleteDC(memory);
        ReleaseDC(None, screen);
        (copied && rows == area.h)
            .then(|| Picture::from_bgra(area.w as usize, area.h as usize, &bytes))
    }
}

/// 窗口所在屏幕的缩放。`GetDpiForMonitor` Windows 8.1 才有
pub fn scale_of(window: HWND) -> f32 {
    type GetDpi = unsafe extern "system" fn(
        windows::Win32::Graphics::Gdi::HMONITOR,
        i32,
        *mut u32,
        *mut u32,
    ) -> windows::core::HRESULT;
    // SAFETY: the function has the documented signature and writes to live locals.
    unsafe {
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        let found = LoadLibraryW(w!("shcore.dll"))
            .ok()
            .and_then(|library| GetProcAddress(library, s!("GetDpiForMonitor")));
        if let Some(found) = found {
            let get: GetDpi = std::mem::transmute(found);
            let (mut x, mut y) = (96u32, 96u32);
            if get(monitor, 0, &mut x, &mut y).is_ok() && x > 0 {
                return x as f32 / 96.0;
            }
        }
    }
    1.0
}

/// 这个窗口自己以为的缩放。没有声明支持高分屏的程序由系统放大，给它发鼠标消息要用它自己的坐标
pub fn own_scale_of(window: HWND) -> Option<f32> {
    type GetDpi = unsafe extern "system" fn(HWND) -> u32;
    // SAFETY: the function has the documented signature.
    unsafe {
        let library = LoadLibraryW(w!("user32.dll")).ok()?;
        let get: GetDpi = std::mem::transmute(GetProcAddress(library, s!("GetDpiForWindow"))?);
        let dpi = get(window);
        (dpi > 0).then(|| dpi as f32 / 96.0)
    }
}

// ───────────────────────────── 合在一起 ─────────────────────────────

pub struct Eyes {
    helper: Option<Helper>,
    /// 助手线程卡死过几次
    lost: u32,
    pages: Pages,
    agree: Vec<String>,
    /// 画面没变时沿用上次认出来的
    last: HashMap<usize, (u64, Vec<Item>)>,
    shots: HashMap<usize, Picture>,
}

fn sum_of(picture: &Picture) -> u64 {
    picture
        .px
        .iter()
        .step_by(3)
        .fold(0xcbf2_9ce4_8422_2325, |sum, p| {
            let color =
                u64::from(p[0] >> 4) << 8 | u64::from(p[1] >> 4) << 4 | u64::from(p[2] >> 4);
            (sum ^ color).wrapping_mul(0x0100_0000_01b3)
        })
}

fn clickable(items: &[Item]) -> bool {
    items.iter().any(|item| !matches!(item.kind, Kind::Text))
}

impl Eyes {
    pub fn new(agree: Vec<String>) -> Eyes {
        Eyes {
            helper: None,
            lost: 0,
            pages: Pages::default(),
            agree,
            last: HashMap::new(),
            shots: HashMap::new(),
        }
    }

    fn ask(&mut self, ask: Ask, seconds: u64) -> Option<Answer> {
        if self.lost >= 3 {
            return None;
        }
        let answer = self
            .helper
            .get_or_insert_with(Helper::start)
            .ask(ask, Duration::from_secs(seconds));
        if answer.is_none() {
            // 对方一直不回话：换一个新线程，旧的留它自己结束
            self.helper = None;
            self.lost += 1;
        }
        answer
    }

    /// 用无障碍接口点第几个元素
    pub fn press(&mut self, index: usize) -> bool {
        matches!(self.ask(Ask::Press(index), 5), Some(Answer::Pressed(true)))
    }

    /// 安装程序现在有哪些窗口，最上面的在前。`only` 给了的话只看这些进程的：装好以后它会启动装好的软件，
    /// 那个软件的窗口不能动
    pub fn windows(&self, family: &Family, only: Option<&[u32]>) -> Vec<HWND> {
        let mut list: Vec<HWND> = Vec::new();
        // SAFETY: the callback only runs during this call and writes to the live vector.
        unsafe {
            let _ = EnumWindows(Some(gather), LPARAM(&mut list as *mut _ as isize));
        }
        list.retain(|window| {
            let mut pid = 0;
            // SAFETY: plain queries on a window handle; a stale handle just fails.
            unsafe {
                GetWindowThreadProcessId(*window, Some(&mut pid));
                family.has(pid)
                    && only.is_none_or(|only| only.contains(&pid))
                    && IsWindowVisible(*window).as_bool()
                    && !IsIconic(*window).as_bool()
            }
        });
        list.retain(|window| {
            let area = area_of(*window);
            area.w >= 100 && area.h >= 60
        });
        list
    }

    pub fn look(&mut self, family: &Family, only: Option<&[u32]>) -> Vec<Screen> {
        let mut screens = Vec::new();
        for window in self.windows(family, only) {
            // 前面有对话框挡着的窗口点不了
            // SAFETY: a plain query on a window handle.
            if !unsafe { IsWindowEnabled(window) }.as_bool() {
                continue;
            }
            let id = window.0 as usize;
            let items = self.items(window);
            let look = self.pages.turn(id, &items);
            screens.push(Screen {
                id,
                title: text_of(window),
                area: area_of(window),
                dialog: class_of(window) == "#32770",
                items,
                look,
            });
        }
        screens
    }

    fn items(&mut self, window: HWND) -> Vec<Item> {
        let id = window.0 as usize;
        let mut items = controls(window);
        if clickable(&items) {
            return items;
        }
        if let Some(Answer::Items(found)) = self.ask(Ask::Look(id), 4) {
            // 标题栏上的最小化、关闭不算
            let own = area_of(window);
            let bar = |item: &Item| item.area.y < own.y + own.h / 9 && item.area.h < own.h / 6;
            if found
                .iter()
                .any(|item| !matches!(item.kind, Kind::Text) && !bar(item))
            {
                return found;
            }
        }
        items.extend(self.drawn(window));
        items
    }

    /// 自己画界面的窗口：看画面
    fn drawn(&mut self, window: HWND) -> Vec<Item> {
        let id = window.0 as usize;
        super::hands::raise(window);
        let area = area_of(window);
        let Some(picture) = capture(area).filter(|p| !p.blank()) else {
            return Vec::new();
        };
        let sum = sum_of(&picture);
        if let Some((_, items)) = self.last.get(&id).filter(|(old, _)| *old == sum) {
            return items.clone();
        }
        let scale = scale_of(window);
        let lines = match self.ask(Ask::Read(Box::new(picture.clone())), 8) {
            Some(Answer::Lines(lines)) => lines,
            _ => Vec::new(),
        };
        let mut items = reading::items(lines, &picture, scale, &self.agree);
        let found = |text: &str, kind, area| Item {
            text: text.to_owned(),
            kind,
            enabled: true,
            area,
            source: Source::Picture,
            handle: 0,
        };
        // 主按钮上的字读得出来时不用再按颜色点一遍
        if let Some(main) = picture.main_button(scale) {
            items.push(found("", Kind::Button, main));
        }
        if let Some((place, on)) = picture.checkbox(scale) {
            items.push(found("", Kind::Check(Some(on)), place));
        }
        for item in &mut items {
            item.area = item.area.moved(area.x, area.y);
        }
        self.last.insert(id, (sum, items.clone()));
        self.shots.insert(id, picture);
        items
    }

    /// 停手时留下的截图
    pub fn shots(&self) -> impl Iterator<Item = &Picture> {
        self.shots.values()
    }
}

/// 屏幕上这一点在窗口里的坐标（按窗口自己的缩放）
pub fn inside(window: HWND, x: i32, y: i32) -> (i32, i32) {
    let mut origin = POINT::default();
    // SAFETY: the point is a live local.
    let _ = unsafe { windows::Win32::Graphics::Gdi::ClientToScreen(window, &mut origin) };
    let ratio = own_scale_of(window).map_or(1.0, |own| own / scale_of(window));
    let fix = |v: i32| (v as f32 * ratio).round() as i32;
    (fix(x - origin.x), fix(y - origin.y))
}
