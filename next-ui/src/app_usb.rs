// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 工具箱 - 制作启动 U 盘。
//!
//! 插上 U 盘，选中它，确认清空，剩下的自动完成；没有下载过 PE 镜像时会先下载。
use super::*;
use crate::modal::{self, ModalAction, ModalButton, ModalPart, ModalSpec, ModalState};

type DisksSlot = Slot<Result<Vec<UsbDisk>, String>>;

#[derive(Default)]
pub(super) struct UsbState {
    disks: Option<Result<Vec<UsbDisk>, String>>,
    slot: DisksSlot,
    loading: bool,
    /// 等待确认清空的 U 盘
    chosen: Option<UsbDisk>,
    confirm: ModalState,
    job: Option<JobHandle>,
}

pub(super) fn open(ui: &mut Ui, s: &mut S) {
    // 上一次还在制作：接着显示
    if busy(s) {
        return;
    }
    s.tools.usb = UsbState::default();
    load(ui, s);
}

/// 正在制作：不能离开、不能关闭
pub(super) fn busy(s: &S) -> bool {
    s.tools.usb.job.as_ref().is_some_and(|job| !job.finished())
}

fn load(ui: &mut Ui, s: &mut S) {
    if s.tools.usb.loading {
        return;
    }
    s.tools.usb.loading = true;
    let (be, slot, proxy) = (s.be.clone(), s.tools.usb.slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let disks = be.usb_disks();
        *lock(&slot) = Some(disks);
        proxy.refresh();
    });
}

pub(super) fn page(ui: &mut Ui, s: &mut S, locked: bool) {
    let loaded = lock(&s.tools.usb.slot).take();
    if let Some(disks) = loaded {
        s.tools.usb.loading = false;
        s.tools.usb.disks = Some(disks);
    }
    let mut dismiss = false;
    if let Some(job) = &s.tools.usb.job {
        match jobs::show(ui, &t!("制作启动 U 盘"), job, &mut s.tools.table) {
            JobAction::Dismiss => dismiss = true,
            JobAction::Restart | JobAction::Copy | JobAction::None => {}
        }
    }
    if dismiss {
        s.tools.usb.job = None;
        load(ui, s);
        ui.rebuild();
    }
    if s.tools.usb.job.is_some() {
        return;
    }

    ui.text(&t!(
        "电脑无法进入系统时，可以从此 U 盘启动，修复启动项、取出文件或重新安装系统。制作时会清空 U 盘，容量至少为 2 GB。"
    ));
    ui.space(4.0);
    let mut chosen = None;
    match s.tools.usb.disks.clone() {
        None => crate::controls_ext::loading_state(ui, &t!("正在查找 U 盘"), ""),
        Some(Err(error)) => {
            crate::controls_ext::empty_state(ui, '\u{E88E}', &t!("无法读取 U 盘"), &error)
        }
        Some(Ok(disks)) if disks.is_empty() => crate::controls_ext::empty_state(
            ui,
            '\u{E88E}',
            &t!("未找到 U 盘"),
            &t!("插入 U 盘后单击“刷新”"),
        ),
        Some(Ok(disks)) => {
            for disk in &disks {
                ui.keyed(disk.number, |ui| {
                    ui.card(|ui| {
                        ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                            crate::controls_ext::icon(ui, '\u{E88E}');
                            ui.column_gap(2.0, |ui| {
                                ui.strong(&disk.name);
                                ui.caption(&describe(disk));
                            });
                            if ui.primary(&t!("制作")).enabled(!locked).clicked() {
                                chosen = Some(disk.clone());
                            }
                        });
                    });
                });
            }
        }
    }
    let loading = s.tools.usb.loading;
    if ui.button(&t!("刷新")).enabled(!loading).clicked() {
        load(ui, s);
    }
    if chosen.is_some() {
        s.tools.usb.chosen = chosen;
        ui.rebuild();
    }
    confirm(ui, s);
}

/// “58.2 GB · E:”
fn describe(disk: &UsbDisk) -> String {
    let size = i18n::format_bytes(disk.bytes);
    if disk.letters.is_empty() {
        size
    } else {
        format!("{size} · {}", disk.letters)
    }
}

fn confirm(ui: &mut Ui, s: &mut S) {
    let chosen = s.tools.usb.chosen.clone();
    let spec = chosen.as_ref().map(|disk| ModalSpec {
        title: t!("是否清空此 U 盘？"),
        parts: vec![
            ModalPart::Text(format!("{}（{}）", disk.name, describe(disk))),
            ModalPart::Text(t!("其中的全部文件将被删除，且无法恢复。")),
        ],
        buttons: vec![
            ModalButton::primary(&t!("清空并制作"), true),
            ModalButton::normal(&t!("取消")),
        ],
    });
    let action = modal::show(ui, &mut s.tools.usb.confirm, spec.as_ref());
    let (Some(disk), Some(action)) = (chosen, action) else {
        return;
    };
    s.tools.usb.chosen = None;
    if action == ModalAction::Button(0) {
        match s.be.usb_start(&disk) {
            Ok(job) => s.tools.usb.job = Some(JobHandle::spawn(job, ui.proxy())),
            Err(error) => ui.toast(&t!("无法开始制作"), &error, Severity::Error),
        }
    }
    ui.rebuild();
}
