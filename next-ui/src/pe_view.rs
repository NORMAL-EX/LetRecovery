// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! PE 端进度界面的画法（数据由 PE 程序整理好传入，文字均已翻译）。
//! 放在这里是为了能在无头预览里出图；PE 程序只负责工作流会话与关闭规则。
use fluent::prelude::*;

/// 窗口大小：四个步骤刚好放得下
pub const WINDOW: (f32, f32) = (560.0, 420.0);

/// 结果横幅
#[derive(Clone, Debug)]
pub enum Banner {
    Success(String),
    Warning { title: String, message: String },
    Error { title: String, message: String },
}

/// 进度页
#[derive(Clone, Debug, Default)]
pub struct PeProgress {
    /// 现在在做什么，写成大标题
    pub status: String,
    /// 标题下面的一句提醒；空 = 不显示
    pub hint: String,
    /// 几个大步骤的名称与当前步（= 步骤数表示全部完成）；扩容没有步骤
    pub steps: Option<(Vec<String>, usize)>,
    pub failed: bool,
    /// None = 不确定
    pub percent: Option<u8>,
    pub banner: Option<Banner>,
}

/// 详细信息页
#[derive(Clone, Debug, Default)]
pub struct PeDetail {
    pub title: String,
    pub subtitle: String,
    pub rows: Vec<(String, String)>,
    pub note: String,
    /// 下一页按钮的文字；空 = 没有下一页
    pub next_label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeAction {
    None,
    Details,
    Close,
    Back,
    Next,
}

/// PE 端进度页：现在在做什么、一根进度条、几个大步骤，都靠左。不放任何按钮（完成后工作流自己重启；失败时弹出日志对话框）。
/// 具体在校验哪个文件、导入哪个驱动只写进日志，用户用不着看
pub fn progress(ui: &mut Ui, v: &PeProgress) {
    ui.hide_page_title();
    ui.column_gap(4.0, |ui| {
        ui.subtitle(&v.status);
        if !v.hint.is_empty() {
            ui.hint(&v.hint);
        }
    });
    match &v.banner {
        // 完成时不显示提示栏，标题已经说了
        Some(Banner::Success(_)) | None => {}
        // 警告与失败要说明原因
        Some(Banner::Warning { title, message }) => {
            ui.infobar(title, message, Severity::Warning);
        }
        Some(Banner::Error { title, message }) => {
            ui.infobar(title, message, Severity::Error);
        }
    }
    if !v.failed {
        ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
            ui.progress(v.percent.map(|p| f64::from(p) / 100.0)).fill();
            // 数字的位数变了，进度条的长度不跟着变
            let text = v.percent.map(|p| format!("{p}%")).unwrap_or_default();
            ui.label(&text).min_width(40.0);
        });
    }
    if let Some((titles, current)) = &v.steps {
        ui.space(4.0);
        let mut current = *current;
        let refs: Vec<&str> = titles.iter().map(|t| t.as_str()).collect();
        ui.steps(&mut current, &refs).vertical().error(v.failed);
    }
}

/// `back` 是返回按钮的提示文字
pub fn detail(ui: &mut Ui, v: &PeDetail, back: &str) -> PeAction {
    // 返回：标题左边的返回按钮（与主界面导航栏的返回按钮相同的图标），不放“返回”链接
    let back = ui.row(|ui| {
        let back = ui.icon_button('\u{E72B}').tooltip(back).clicked();
        ui.subtitle(&v.title);
        back
    });
    if back {
        return PeAction::Back;
    }
    if !v.subtitle.is_empty() {
        ui.hint(&v.subtitle);
    }
    if !v.rows.is_empty() {
        ui.card(|ui| {
            ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                for (k, val) in &v.rows {
                    ui.hint(k);
                    ui.text(val);
                }
            });
        });
    }
    if !v.note.is_empty() {
        ui.caption(&v.note);
    }
    if !v.next_label.is_empty() && ui.right(|ui| ui.button(&v.next_label).min_width(96.0).clicked())
    {
        return PeAction::Next;
    }
    PeAction::None
}
