//! 界面代码出错（panic）时保住程序（LetRecovery 补丁 0009）。
//!
//! 窗口过程由系统调用，panic 从里面传出去，整个进程会立刻消失，用户看到的就是闪退，日志里也什么都没有。这里把它截住：
//! 这一次的事作废，画面整个重画，程序接着用。原因由应用装的 panic 钩子写进日志。
//!
//! 还有一种出错是被套着再进来一次：应用的界面函数里打开了系统的对话框（选文件、回收站的询问），那个对话框转自己的消息循环，
//! 窗口过程又被叫起来。这时再进界面，界面函数会被当成空的再跑一遍，把控件全清掉，窗口变白，外面那一层接着用还可能出错。
//! [`building`] 让窗口过程知道现在不能进来（win.rs 的 `waiting`）。
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// 运行一段代码；出错时返回 None
pub(crate) fn run<R>(f: impl FnOnce() -> R) -> Option<R> { catch_unwind(AssertUnwindSafe(f)).ok() }

thread_local! { static BUILDING: Cell<bool> = const { Cell::new(false) }; }
/// 应用的界面函数正在运行
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) fn building() -> bool { BUILDING.get() }
/// 界面函数运行期间拿着它；出错时也会放开
pub(crate) struct Building(bool);
impl Building { pub(crate) fn start() -> Building { Building(BUILDING.replace(true)) } }
impl Drop for Building { fn drop(&mut self) { BUILDING.set(self.0); } }

#[cfg(test)]
mod tests {
    use crate::app::headless::Headless;
    use crate::app::{App, Ui};
    use crate::res::Theme;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    /// 界面：`bad` 为真时画到一半出错。返回 (无头窗口, bad, 画完整的次数)
    fn window(bad: bool) -> (Headless, Rc<Cell<bool>>, Rc<Cell<u32>>) {
        let (bad, done) = (Rc::new(Cell::new(bad)), Rc::new(Cell::new(0)));
        let (b, d) = (bad.clone(), done.clone());
        let app = App::new("t").page("t", '\0', move |ui: &mut Ui, _: &mut ()| {
            ui.card(|ui| {
                ui.text("前半");
                ui.row(|ui| { if b.get() { panic!("故意的"); } ui.button("后半").clicked() });
            });
            d.set(d.get() + 1);
        });
        let (cfg, build) = app.into_parts(());
        let h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        (h, bad, done)
    }

    /// 过一段时间。settle 在没有动画时就停下，等不到定时的重试
    fn pass(h: &mut Headless, secs: f64) { for _ in 0..(secs * 60.0) as u32 { h.step(1.0 / 60.0); } }
    /// 页面上的按钮都在哪里
    fn buttons(h: &mut Headless) -> Vec<crate::geom::Rect> { h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<crate::app::widgets::ButtonW>()).map(|b| b.b.rect).collect() }

    /// 界面函数画到一半出错：窗口还在，问题过去以后自己恢复
    #[test]
    fn a_page_that_fails_once_comes_back() {
        let (mut h, bad, done) = window(false);
        h.settle(0.3);
        assert!(done.get() > 0);
        bad.set(true);
        h.root.refresh();
        h.frame();
        bad.set(false);
        done.set(0);
        pass(&mut h, 0.3);
        assert!(done.get() > 0, "出过一次错以后不再调用界面函数了");
        assert!(buttons(&mut h).len() == 1);
    }

    /// 一直出错：换成一页说明，不再一遍遍调用；点“重试”再来
    #[test]
    fn a_page_that_keeps_failing_is_replaced_until_the_user_retries() {
        let (mut h, bad, done) = window(true);
        pass(&mut h, 0.5);
        assert_eq!(done.get(), 0);
        let retry = *buttons(&mut h).first().expect("没有“重试”按钮");
        // 说明显示着的时候不再反复调用，免得一直闪
        let builds = h.root.stats.builds;
        pass(&mut h, 1.0);
        assert!(h.root.stats.builds - builds < 3);
        bad.set(false);
        let org = h.root.page_org;
        h.click(org.0 + retry.x + 10.0, org.1 + retry.y + 10.0);
        pass(&mut h, 0.5);
        assert!(done.get() > 0);
    }

    /// 一页出错不连累别的页：换一页就重新来过
    #[test]
    fn another_page_still_works() {
        let app = App::new("t").page("坏", '\0', |_: &mut Ui, _: &mut ()| panic!("故意的")).page("好", '\0', |ui: &mut Ui, _: &mut ()| { ui.button("好").clicked(); });
        let (cfg, build) = app.into_parts(());
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        pass(&mut h, 0.5);
        let text = |h: &mut Headless| h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<crate::app::widgets::ButtonW>()).map(|b| b.b.text.to_string()).collect::<Vec<_>>();
        assert_eq!(text(&mut h), ["重试"]);
        h.with_ctx(|root, cx| root.switch_page(1, cx));
        pass(&mut h, 0.5);
        assert_eq!(text(&mut h), ["好"]);
    }

    /// 界面函数运行期间认得出来，正常返回、出错以后都收回去
    #[test]
    fn a_running_build_can_be_recognised() {
        let (bad, seen) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
        let (b, s) = (bad.clone(), seen.clone());
        let app = App::new("t").page("t", '\0', move |ui: &mut Ui, _: &mut ()| {
            s.borrow_mut().push(super::building());
            ui.text("一行字");
            if b.get() { panic!("故意的"); }
        });
        let (cfg, build) = app.into_parts(());
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.3);
        assert!(!super::building());
        bad.set(true);
        h.root.refresh();
        h.frame();
        assert!(!super::building());
        assert!(seen.borrow().len() >= 2 && seen.borrow().iter().all(|inside| *inside));
    }

    #[test]
    fn a_failure_is_contained() {
        assert_eq!(super::run(|| 1), Some(1));
        assert_eq!(super::run(|| -> u8 { panic!("故意的") }), None);
    }
}
