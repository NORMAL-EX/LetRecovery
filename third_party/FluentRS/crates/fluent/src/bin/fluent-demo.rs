//! fluent-demo：垂直切片演示程序（Windows）。参数：--theme=dark  --accent=#基色,#L1,#L2,#L3,#D1,#D2,#D3  --no-mica
//! --force-no-dwm（强制走无 DWM 降级路径）  --simulate-missing=dwmapi.dll,imm32.dll,...（模拟 DLL 缺失）  --no-animations
//! Windows 上使用 no_main：由静态 CRT 直接调用 main，不经 std 运行时的初始化/退出清理（后者引用 stdout 句柄写入，
//! 会把 ntdll!NtWriteFile 等带进静态导入表）。
#![windows_subsystem = "windows"]
#![cfg_attr(windows, no_main)]

#[cfg(windows)]
#[no_mangle]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    let code = fluent::win32::run_demo();
    // 直接 ExitProcess：std::process::exit 会先执行 rt::cleanup（刷新 stdout），同样会引入 ntdll 导入。
    unsafe { fluent::sys::ExitProcess(code as u32) }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("fluent-demo 只在 Windows 上运行；其它平台请用 fluent-headless 离屏渲染。");
    std::process::exit(2);
}
