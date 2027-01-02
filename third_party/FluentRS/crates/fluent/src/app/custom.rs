//! 自定义控件入口（LetRecovery Next 提出）。
//!
//! 应用自己实现 [`crate::ext::Control`]，经 [`Ui::custom`] 放进页面：身份、排版、局部重绘、命中测试、
//! 指针捕获、键盘焦点与内置控件完全相同。`input` 返回 true → 下一次构建 `clicked()` 为真；
//! `take_changed` 返回 true → `changed()` 为真。
use super::ui::{Resp, Ui};
use crate::ext::Control;
impl<'a> Ui<'a> {
    /// 放一个自定义控件：首次构建时用 `make` 创建并保留在同一调用位置；`update` 每次构建都会调用，
    /// 用来把应用状态写进控件（只改真正变了的字段，视觉指纹不变就不会重画）。
    #[track_caller]
    pub fn custom<T: Control + 'static>(&mut self, make: impl FnOnce() -> T, update: impl FnOnce(&mut T)) -> Resp<'_, 'a, T> {
        let id = self.next_id();
        let (w, mut ev, _) = self.widget(id, make);
        update(w);
        if w.take_changed() { ev.changed = true; }
        Resp::new(self, id, ev)
    }
}
