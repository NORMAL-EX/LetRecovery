// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新系统第一次进入桌面后的收尾：安装选好的软件（第一阶段没下载成功的在这里重新下载）、放好软件清单、
//! 保留 LetRecovery、上报安装成功，最后清理掉本次安装留下的东西（日志除外）。
//!
//! 由暂存在 `LetRecovery_Scripts` 里的辅助程序执行（`--internal-desktop-stage`）。工作在后台线程里做，
//! 界面（右下角的小弹窗，`next_ui::toast`）只读 [`Stage::status`]。做到一半重启的话，下次登录由计划任务接着做，
//! 已经装好的不会重装；最多重来几次，不会无限下去。
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::first_logon_runner::{installer_argument, run_hidden, FirstLogonConfig};
use crate::install_stats::TICKET_FILE_NAME as REPORT_FILE_NAME;
use crate::software_install::{
    first_logon_plan_bytes, FirstLogonSoftwarePlanEntry, SelectedSoftwarePackage,
    STAGING_DIRECTORY_NAME,
};

/// 安装配置里的一行（`[Advanced]`）。旧版 PE 会拒绝不认识的键，所以只有声明了这项能力的 PE 才写
pub const CONFIG_KEY: &str = "DesktopStage";
pub const PE_CAPABILITY: &str = "desktop-stage-v1";

/// 两端 `main` 识别的内部命令
pub const ARGUMENT: &str = "--internal-desktop-stage";
const FILE_NAME: &str = "desktop-stage.json";
/// 有它就说明收尾还没做完，启动脚本和清理任务不能删暂存目录
pub(crate) const PENDING_FILE_NAME: &str = "desktop-stage.pending";
const STATE_FILE_NAME: &str = "desktop-stage.state";
const LOCK_FILE_NAME: &str = "desktop-stage.lock";
const REPORT_URL: &str = "https://api.cloud-pe.cn/v1/install";
const SCHEMA: u32 = 1;
const MAX_FILE_BYTES: u64 = 4 << 20;

/// 最多从头来几次（中途重启、断电）
const MAX_RUNS: usize = 3;
const DOWNLOAD_ATTEMPTS: u32 = 3;
const INSTALLER_TIMEOUT_MS: u32 = 1_800_000;
const INSTALL_ATTEMPTS: u32 = 2;
/// 等桌面、等网络最多多久
const DESKTOP_WAIT: Duration = Duration::from_secs(180);
const NETWORK_WAIT: Duration = Duration::from_secs(300);
/// 完成、失败的样子停留多久，让人看得清
const SHOW_DONE: Duration = Duration::from_millis(1300);
const SHOW_FAILED: Duration = Duration::from_millis(2600);
const SHOW_SUMMARY: Duration = Duration::from_secs(5);

/// 装好系统以后还要做什么；安装时写进新系统
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopStage {
    pub schema: u32,
    /// 界面语言
    pub language: String,
    /// 第一阶段没有下载成功的软件
    pub deferred_software: Vec<SelectedSoftwarePackage>,
    /// 重装前装着的软件（文本），放到桌面；空 = 不放
    pub software_list: String,
    /// LetRecovery 在别的盘上、重装后还在：除盘符以外的文件夹，如 `Tools\LetRecovery`。给它在桌面建快捷方式
    pub keep_folder: String,
}

impl DesktopStage {
    pub fn is_empty(&self) -> bool {
        self.deferred_software.is_empty()
            && self.software_list.is_empty()
            && self.keep_folder.is_empty()
    }

    /// 放进安装配置里带给 PE
    pub fn encode(&self) -> Result<String> {
        use base64::Engine as _;
        let json = serde_json::to_vec(self).context("serialize desktop stage")?;
        Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json))
    }

    pub fn decode(text: &str) -> Result<Self> {
        use base64::Engine as _;
        if text.len() as u64 > MAX_FILE_BYTES * 2 {
            bail!("desktop stage configuration is too large");
        }
        let json = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(text.trim())
            .context("decode desktop stage")?;
        let stage: Self = serde_json::from_slice(&json).context("parse desktop stage")?;
        stage.validate()?;
        Ok(stage)
    }

    fn validate(&self) -> Result<()> {
        if self.schema != SCHEMA && !(self.schema == 0 && self.is_empty()) {
            bail!("unsupported desktop stage schema {}", self.schema);
        }
        crate::software_install::validate_selected_packages(&self.deferred_software)?;
        if !self.keep_folder.is_empty() && !is_plain_folder(&self.keep_folder) {
            bail!("unsafe folder {:?}", self.keep_folder);
        }
        Ok(())
    }

    /// 新建一份，填好版本号
    pub fn new(language: &str) -> Self {
        Self {
            schema: SCHEMA,
            language: language.to_owned(),
            ..Self::default()
        }
    }
}

/// 不带盘符的普通相对路径
fn is_plain_folder(path: &str) -> bool {
    !path.contains([':', '/', '"', '*', '?', '<', '>', '|', '\r', '\n'])
        && path
            .split('\\')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// 安装时写进新系统的暂存目录
pub fn stage(target_partition: &str, stage: &DesktopStage) -> Result<()> {
    stage.validate()?;
    let drive = target_partition.trim().trim_end_matches(['\\', '/']);
    if drive.len() != 2 || !drive.ends_with(':') {
        bail!("target partition must be a drive letter, got {target_partition:?}");
    }
    let directory = PathBuf::from(format!("{drive}\\")).join("LetRecovery_Scripts");
    std::fs::create_dir_all(&directory)?;
    let path = directory.join(FILE_NAME);
    std::fs::write(&path, serde_json::to_vec(stage)?)
        .with_context(|| format!("write {}", path.display()))?;
    let back: DesktopStage = read_json(&path)?;
    if back != *stage {
        bail!("{} readback mismatch", path.display());
    }
    Ok(())
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let metadata =
        std::fs::symlink_metadata(path).with_context(|| format!("inspect {}", path.display()))?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES {
        bail!("{} is not an ordinary bounded file", path.display());
    }
    serde_json::from_slice(&std::fs::read(path)?)
        .with_context(|| format!("parse {}", path.display()))
}

/// 首次登录流程结束时调用：留下标记，并登记“重启后接着做”。没有软件要装也要走一遍，最后的清理在那里做。
/// 返回 false 时由启动脚本直接清理暂存目录
pub(crate) fn prepare(directory: &Path) -> bool {
    if let Err(error) = std::fs::write(directory.join(PENDING_FILE_NAME), b"1") {
        log::warn!("[DESKTOP] cannot write the pending marker: {error}");
        return false;
    }
    if let Err(error) = crate::first_logon::register_desktop_stage_task() {
        // 登记不上只影响中途重启的情况
        log::warn!("[DESKTOP] cannot register the resume task: {error:#}");
    }
    true
}

/// 要装的一个软件
#[derive(Clone, Debug, PartialEq)]
struct Package {
    entry: FirstLogonSoftwarePlanEntry,
    /// 第一阶段没有下载成功，要先下载
    url: Option<String>,
    /// 下载完要核对的 SHA-256
    sha256: Option<String>,
}

#[derive(Default)]
struct Work {
    stage: DesktopStage,
    packages: Vec<Package>,
}

impl Work {
    fn read(directory: &Path) -> Work {
        let stage: DesktopStage = match read_json::<DesktopStage>(&directory.join(FILE_NAME)) {
            Ok(stage) if stage.validate().is_ok() => stage,
            _ => DesktopStage::default(),
        };
        let mut packages: Vec<Package> = FirstLogonConfig::read(directory)
            .ok()
            .and_then(|config| serde_json::from_value(config.software_plan).ok())
            .map(|plan: Vec<FirstLogonSoftwarePlanEntry>| {
                plan.into_iter()
                    .map(|entry| Package {
                        entry,
                        url: None,
                        sha256: None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let deferred: Vec<FirstLogonSoftwarePlanEntry> =
            first_logon_plan_bytes(&stage.deferred_software)
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default();
        for (entry, package) in deferred.into_iter().zip(&stage.deferred_software) {
            // 同一个软件只装一次
            if !packages.iter().any(|known| known.entry.id == entry.id) {
                packages.push(Package {
                    entry,
                    url: Some(package.download_url.clone()),
                    sha256: package.sha256.clone(),
                });
            }
        }
        Work { stage, packages }
    }
}

// ───────────────────────────── 给界面看的状态 ─────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    /// 还没轮到
    Waiting,
    #[default]
    Busy,
    Done,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    /// 上面的小字
    pub caption: String,
    pub title: String,
    /// “2/5”
    pub count: String,
    pub progress: Option<f32>,
    pub mark: Mark,
    /// 要装好几个软件时，整张单子；只有一个时是空的
    pub rows: Vec<Row>,
    /// 单子上面的标题
    pub heading: String,
}

/// 单子里的一个软件
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub name: String,
    /// “下载中 · 43%”“已安装”
    pub detail: String,
    pub progress: Option<f32>,
    pub mark: Mark,
}

#[derive(Clone, Copy)]
enum Text {
    Queued,
    YourTurn,
    InstallingApps,
    SomeLeft,
    Waiting,
    Downloading,
    Installing,
    Installed,
    DownloadFailed,
    InstallFailed,
    Finished,
    AllInstalled,
    SomeFailed,
    RestoringFiles,
    RestoringTitle,
    CheckingFiles,
    OpeningDesktop,
    RestoreFailed,
    RestartToRetry,
    SoftwareListName,
}

/// 辅助程序不带主程序的语言文件，这里只有弹窗用到的十几句
fn text(language: &str, text: Text) -> String {
    let table: [&str; 5] = match text {
        Text::Queued => ["等待中", "Waiting", "待機中", "대기 중", "En attente"],
        Text::YourTurn => [
            "请在它的窗口里继续",
            "Continue in its window",
            "ウィンドウで続けてください",
            "해당 창에서 계속하세요",
            "Continuez dans sa fenêtre",
        ],
        Text::InstallingApps => [
            "正在安装软件",
            "Installing your apps",
            "アプリをインストールしています",
            "앱을 설치하는 중",
            "Installation de vos applications",
        ],
        Text::SomeLeft => [
            "有软件没有装好",
            "Some apps were not installed",
            "一部のアプリをインストールできませんでした",
            "일부 앱을 설치하지 못했습니다",
            "Certaines applications manquent",
        ],
        Text::Waiting => [
            "等待网络",
            "Waiting for the network",
            "ネットワークを待っています",
            "네트워크 대기 중",
            "En attente du réseau",
        ],
        Text::Downloading => [
            "下载中",
            "Downloading",
            "ダウンロード中",
            "다운로드 중",
            "Téléchargement",
        ],
        Text::Installing => [
            "安装中",
            "Installing",
            "インストール中",
            "설치 중",
            "Installation",
        ],
        Text::Installed => [
            "已安装",
            "Installed",
            "インストール済み",
            "설치됨",
            "Installé",
        ],
        Text::DownloadFailed => [
            "下载失败",
            "Download failed",
            "ダウンロードに失敗しました",
            "다운로드 실패",
            "Échec du téléchargement",
        ],
        Text::InstallFailed => [
            "安装失败",
            "Could not install",
            "インストールできませんでした",
            "설치하지 못했습니다",
            "Installation impossible",
        ],
        Text::Finished => ["全部完成", "All done", "すべて完了", "모두 완료", "Terminé"],
        Text::AllInstalled => [
            "软件已全部安装完成",
            "Your apps are ready",
            "アプリの準備ができました",
            "앱 설치가 끝났습니다",
            "Vos applications sont prêtes",
        ],
        Text::SomeFailed => [
            "以下软件未能安装",
            "Not installed",
            "インストールできなかったもの",
            "설치하지 못한 항목",
            "Non installées",
        ],
        Text::RestoringFiles => [
            "文件恢复中",
            "Restoring files",
            "ファイルを復元中",
            "파일 복원 중",
            "Restauration des fichiers",
        ],
        Text::RestoringTitle => [
            "正在恢复个人文件",
            "Putting your files back",
            "個人ファイルを元に戻しています",
            "개인 파일을 되돌리는 중",
            "Vos fichiers reviennent à leur place",
        ],
        Text::CheckingFiles => [
            "正在校验文件",
            "Checking your files",
            "ファイルを確認しています",
            "파일을 확인하는 중",
            "Vérification des fichiers",
        ],
        Text::OpeningDesktop => [
            "正在打开桌面",
            "Opening the desktop",
            "デスクトップを開いています",
            "바탕 화면을 여는 중",
            "Ouverture du bureau",
        ],
        Text::RestoreFailed => [
            "文件恢复未完成",
            "Files were not restored",
            "ファイルを復元できませんでした",
            "파일 복원이 끝나지 않았습니다",
            "Restauration inachevée",
        ],
        Text::RestartToRetry => [
            "请重启电脑后重试",
            "Restart the PC to try again",
            "PC を再起動してもう一度お試しください",
            "PC를 다시 시작해 다시 시도하세요",
            "Redémarrez le PC pour réessayer",
        ],
        Text::SoftwareListName => [
            "重装前的软件",
            "Apps before reinstall",
            "再インストール前のアプリ",
            "재설치 전의 앱",
            "Applications avant réinstallation",
        ],
    };
    let german = match text {
        Text::Queued => "Wartet",
        Text::YourTurn => "Bitte in dessen Fenster fortfahren",
        Text::InstallingApps => "Ihre Apps werden installiert",
        Text::SomeLeft => "Einige Apps fehlen",
        Text::Waiting => "Warten auf das Netzwerk",
        Text::Downloading => "Wird heruntergeladen",
        Text::Installing => "Wird installiert",
        Text::Installed => "Installiert",
        Text::DownloadFailed => "Download fehlgeschlagen",
        Text::InstallFailed => "Installation nicht möglich",
        Text::Finished => "Fertig",
        Text::AllInstalled => "Ihre Apps sind bereit",
        Text::SomeFailed => "Nicht installiert",
        Text::RestoringFiles => "Dateien werden wiederhergestellt",
        Text::RestoringTitle => "Ihre Dateien kommen zurück",
        Text::CheckingFiles => "Dateien werden geprüft",
        Text::OpeningDesktop => "Der Desktop wird geöffnet",
        Text::RestoreFailed => "Dateien nicht wiederhergestellt",
        Text::RestartToRetry => "Starten Sie den PC neu und versuchen Sie es erneut",
        Text::SoftwareListName => "Apps vor der Neuinstallation",
    };
    match language {
        "zh-TW" => crate::traditional_chinese::to_traditional_chinese(table[0]),
        "en-US" => table[1].to_owned(),
        "ja-JP" => table[2].to_owned(),
        "ko-KR" => table[3].to_owned(),
        "fr-FR" => table[4].to_owned(),
        "de-DE" => german.to_owned(),
        _ => table[0].to_owned(),
    }
}

/// 桌面启动之前恢复个人文件时，弹窗显示什么
pub fn restore_status(
    directory_language: &str,
    progress: crate::first_logon::RestoreProgress,
) -> Status {
    use crate::first_logon::RestoreStep;
    let (caption, title, mark) = match progress.step {
        RestoreStep::Restoring => (Text::RestoringFiles, Text::RestoringTitle, Mark::Busy),
        RestoreStep::Verifying => (Text::RestoringFiles, Text::CheckingFiles, Mark::Busy),
        RestoreStep::StartingDesktop => (Text::Finished, Text::OpeningDesktop, Mark::Done),
        RestoreStep::Failed => (Text::RestoreFailed, Text::RestartToRetry, Mark::Failed),
    };
    Status {
        caption: text(directory_language, caption),
        title: text(directory_language, title),
        count: String::new(),
        progress: Some(f32::from(progress.percent) / 100.0),
        mark,
        ..Status::default()
    }
}

/// 这次安装用的界面语言；读不到时用中文
pub fn staged_language() -> String {
    scripts_directory()
        .and_then(|directory| read_json::<DesktopStage>(&directory.join(FILE_NAME)))
        .map(|stage| stage.language)
        .unwrap_or_default()
}

// ───────────────────────────── 执行 ─────────────────────────────

type Shared = Arc<Mutex<Option<Status>>>;

fn lock(shared: &Shared) -> MutexGuard<'_, Option<Status>> {
    shared.lock().unwrap_or_else(|error| error.into_inner())
}

/// 正在后台进行的收尾
pub struct Stage {
    status: Shared,
    worker: std::thread::JoinHandle<()>,
}

impl Stage {
    /// 现在显示什么；做完了返回 None，弹窗可以收起
    pub fn status(&self) -> Option<Status> {
        if self.worker.is_finished() {
            None
        } else {
            lock(&self.status).clone()
        }
    }

    /// 有没有要显示的：桌面出现之前、软件都装完之后没有
    pub fn has_status(&self) -> bool {
        lock(&self.status).is_some()
    }

    pub fn is_finished(&self) -> bool {
        self.worker.is_finished()
    }

    pub fn wait(self) {
        let _ = self.worker.join();
    }
}

fn scripts_directory() -> Result<PathBuf> {
    let drive = std::env::var("SystemDrive").context("SystemDrive is unavailable")?;
    Ok(PathBuf::from(format!("{drive}\\")).join("LetRecovery_Scripts"))
}

/// 开始收尾；没有要做的，或者已经有一个在做时返回 None
pub fn start() -> Option<Stage> {
    let directory = scripts_directory().ok()?;
    if !directory.join(PENDING_FILE_NAME).is_file() {
        return None;
    }
    let guard = single_instance(&directory)?;
    let work = Work::read(&directory);
    let status: Shared = Arc::default();
    let shared = status.clone();
    let worker = std::thread::spawn(move || {
        let _guard = guard;
        Worker {
            directory,
            status: shared,
            work,
            failed: Vec::new(),
        }
        .run();
    });
    Some(Stage { status, worker })
}

/// 自动化测试用：不显示弹窗，做完才返回
pub(crate) fn run_without_window() {
    if let Some(stage) = start() {
        stage.wait();
    }
}

/// 登录任务和首次登录流程可能同时启动它：占住一个文件，后来的直接退出
fn single_instance(directory: &Path) -> Option<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.create(true).truncate(false).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    options.open(directory.join(LOCK_FILE_NAME)).ok()
}

struct Worker {
    directory: PathBuf,
    status: Shared,
    work: Work,
    /// 没有装好的软件
    failed: Vec<String>,
}

impl Worker {
    fn run(&mut self) {
        let runs = self.count_run();
        note(&format!(
            "started run={runs} packages={}",
            self.work.packages.len()
        ));
        wait_for_desktop();
        if runs <= MAX_RUNS {
            self.install_all();
            // 弹窗到这里就可以收起；后面的事很快，也不用用户操心
            *lock(&self.status) = None;
            self.place_software_list();
            self.keep_program();
        } else {
            note("gave up after repeated restarts");
            self.failed.push("restart".to_owned());
        }
        self.report_success();
        self.finish();
    }

    /// 状态文件每行一条：`run`，或者 `done <软件编号>`
    fn state(&self) -> Vec<String> {
        std::fs::read_to_string(self.directory.join(STATE_FILE_NAME))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn remember(&self, line: &str) {
        use std::io::Write as _;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.directory.join(STATE_FILE_NAME))
        {
            let _ = writeln!(file, "{line}").and_then(|()| file.sync_all());
        }
    }

    fn count_run(&self) -> usize {
        self.remember("run");
        self.state().iter().filter(|line| *line == "run").count()
    }

    fn show(&self, caption: Text, title: &str, count: &str, progress: Option<f32>, mark: Mark) {
        let mut caption_text = text(&self.work.stage.language, caption);
        if let (Mark::Busy, Some(progress)) = (mark, progress) {
            caption_text.push_str(&format!(" · {}%", (progress * 100.0).floor() as u32));
        }
        let mut status = lock(&self.status);
        let mut rows = status.take().map(|old| old.rows).unwrap_or_default();
        if let Some(row) = rows.iter_mut().find(|row| row.name == title) {
            row.detail.clone_from(&caption_text);
            (row.progress, row.mark) = (progress, mark);
        }
        let heading = match caption {
            Text::Finished => title.to_owned(),
            Text::SomeFailed => text(&self.work.stage.language, Text::SomeLeft),
            _ => text(&self.work.stage.language, Text::InstallingApps),
        };
        *status = Some(Status {
            caption: caption_text,
            title: title.to_owned(),
            count: count.to_owned(),
            progress,
            mark,
            rows,
            heading,
        });
    }

    /// 要装好几个时列一张单子；上次重启之前已经装好的直接打勾
    fn list(&self, finished: &[String]) {
        let packages = &self.work.packages;
        if packages.len() < 2 {
            return;
        }
        let say = |what| text(&self.work.stage.language, what);
        let rows = packages.iter().map(|package| {
            let done = finished.contains(&format!("done {}", package.entry.id));
            Row {
                name: package.entry.name.clone(),
                detail: say(if done { Text::Installed } else { Text::Queued }),
                progress: None,
                mark: if done { Mark::Done } else { Mark::Waiting },
            }
        });
        *lock(&self.status) = Some(Status {
            rows: rows.collect(),
            heading: say(Text::InstallingApps),
            ..Status::default()
        });
    }

    fn install_all(&mut self) {
        let finished = self.state();
        let packages = self.work.packages.clone();
        let total = packages.len();
        self.list(&finished);
        for (index, package) in packages.iter().enumerate() {
            let id = &package.entry.id;
            if finished.contains(&format!("done {id}")) {
                continue;
            }
            let count = if total > 1 {
                format!("{}/{total}", index + 1)
            } else {
                String::new()
            };
            let name = package.entry.name.as_str();
            let result = self.fetch(package, &count).and_then(|installer| {
                self.show(Text::Installing, name, &count, None, Mark::Busy);
                // 它的窗口要用户自己点的时候说一声
                let turn = &mut || {
                    self.show(Text::YourTurn, name, &count, None, Mark::Busy);
                };
                install(&package.entry, &installer, turn)
                    .map(|code| (installer, code))
                    .map_err(|error| (Text::InstallFailed, error))
            });
            match result {
                Ok((installer, code)) => {
                    note(&format!("software id={id} installed exit={code}"));
                    self.remember(&format!("done {id}"));
                    let _ = std::fs::remove_file(installer);
                    self.show(Text::Installed, name, &count, Some(1.0), Mark::Done);
                    std::thread::sleep(SHOW_DONE);
                }
                Err((caption, error)) => {
                    note(&format!("software id={id} failed: {error:#}"));
                    self.failed.push(name.to_owned());
                    self.show(caption, name, &count, None, Mark::Failed);
                    std::thread::sleep(SHOW_FAILED);
                }
            }
        }
        if total == 0 {
            return;
        }
        if self.failed.is_empty() {
            // 只有一个时，刚才的对勾已经说明了
            if total > 1 {
                let title = text(&self.work.stage.language, Text::AllInstalled);
                self.show(Text::Finished, &title, "", Some(1.0), Mark::Done);
                std::thread::sleep(SHOW_SUMMARY);
            }
        } else {
            let names = self.failed.join("、");
            self.show(Text::SomeFailed, &names, "", None, Mark::Failed);
            std::thread::sleep(SHOW_SUMMARY * 2);
        }
    }

    /// 准备好安装包：带进来的直接用，第一阶段没下载成功的现在下载
    fn fetch(&self, package: &Package, count: &str) -> Result<PathBuf, (Text, anyhow::Error)> {
        let filename = package.entry.filename.as_str();
        let plain = Path::new(filename)
            .file_name()
            .and_then(|name| name.to_str())
            == Some(filename);
        if !plain {
            return Err((Text::InstallFailed, anyhow::anyhow!("invalid file name")));
        }
        let folder = self.directory.join(STAGING_DIRECTORY_NAME);
        let installer = folder.join(filename);
        if installer.is_file() {
            return Ok(installer);
        }
        let Some(url) = &package.url else {
            return Err((Text::InstallFailed, anyhow::anyhow!("installer is missing")));
        };
        self.download(package, url, &folder, &installer, count)
            .map(|()| installer)
            .map_err(|error| (Text::DownloadFailed, error))
    }

    fn download(
        &self,
        package: &Package,
        url: &str,
        folder: &Path,
        installer: &Path,
        count: &str,
    ) -> Result<()> {
        use std::io::Write as _;
        std::fs::create_dir_all(folder)?;
        let name = package.entry.name.as_str();
        let partial = folder.join(format!("{}.part", package.entry.filename));
        let started = Instant::now();
        let mut attempt = 0;
        loop {
            let mut file = std::fs::File::create(&partial)?;
            let mut shown = Instant::now() - Duration::from_secs(1);
            let result = crate::winhttp::get(url, &mut |data, done, total| {
                file.write_all(data)?;
                if shown.elapsed() >= Duration::from_millis(100) {
                    shown = Instant::now();
                    let progress = total
                        .filter(|total| *total > 0)
                        .map(|total| done as f32 / total as f32);
                    self.show(Text::Downloading, name, count, progress, Mark::Busy);
                }
                Ok(true)
            });
            let error = match result {
                Ok(()) if file.metadata()?.len() > 0 => {
                    file.sync_all()?;
                    drop(file);
                    if let Err(error) = crate::software_install::verify_installer(
                        &partial,
                        package.sha256.as_deref(),
                    ) {
                        // 不是原来的文件：再下一次多半还是它
                        let _ = std::fs::remove_file(&partial);
                        return Err(error);
                    }
                    return std::fs::rename(&partial, installer).context("publish the download");
                }
                Ok(()) => anyhow::anyhow!("empty download"),
                Err(error) => error,
            };
            drop(file);
            let _ = std::fs::remove_file(&partial);
            // 服务器说没有这个文件：再试也一样
            if error.downcast_ref::<crate::winhttp::Rejected>().is_some() {
                return Err(error);
            }
            // 刚进桌面时网络常常还没连上：这段时间里一直等，不算次数
            if started.elapsed() < NETWORK_WAIT && !network_connected() {
                self.show(Text::Waiting, name, count, None, Mark::Busy);
                std::thread::sleep(Duration::from_secs(3));
                continue;
            }
            attempt += 1;
            if attempt >= DOWNLOAD_ATTEMPTS {
                return Err(error);
            }
            note(&format!("download retry {attempt}: {error:#}"));
            std::thread::sleep(Duration::from_secs(5));
        }
    }

    /// 重装前的软件清单放到桌面
    fn place_software_list(&self) {
        if self.work.stage.software_list.is_empty() {
            return;
        }
        let Some(desktop) = std::env::var_os("USERPROFILE")
            .map(|profile| PathBuf::from(profile).join("Desktop"))
            .filter(|folder| folder.is_dir())
        else {
            return;
        };
        let name = text(&self.work.stage.language, Text::SoftwareListName);
        // 带 BOM，旧版记事本也能正确显示
        let content = format!(
            "\u{feff}{}",
            self.work.stage.software_list.replace('\n', "\r\n")
        );
        if let Err(error) = std::fs::write(desktop.join(format!("{name}.txt")), content) {
            note(&format!("software list: {error}"));
        }
    }

    /// LetRecovery 在别的盘上：盘符可能变了，逐个盘找到它，在桌面建快捷方式
    fn keep_program(&self) {
        let folder = &self.work.stage.keep_folder;
        if folder.is_empty() {
            return;
        }
        let found = (b'C'..=b'Z')
            .map(|letter| PathBuf::from(format!("{}:\\{folder}", char::from(letter))))
            .find(|path| path.join("LetRecovery.exe").is_file());
        let Some(found) = found else {
            note("LetRecovery was not found on any drive");
            return;
        };
        let desktop = std::env::var_os("PUBLIC")
            .map_or_else(|| PathBuf::from(r"C:\Users\Public"), PathBuf::from)
            .join("Desktop");
        if let Err(error) = crate::shortcut::create(
            &desktop.join("LetRecovery.lnk"),
            &found.join("LetRecovery.exe"),
            &found,
        ) {
            note(&format!("shortcut: {error:#}"));
        }
    }

    /// 匿名上报“安装成功”；网络不通时过一会儿再试，几次之后放弃
    fn report_success(&self) {
        let path = self.directory.join(REPORT_FILE_NAME);
        let Ok(report) = read_json::<serde_json::Value>(&path) else {
            return;
        };
        let _ = std::fs::remove_file(&path);
        let field = |name: &str, length: usize| {
            report[name]
                .as_str()
                .filter(|value| {
                    value.len() == length
                        && value
                            .bytes()
                            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                })
                .map(str::to_owned)
        };
        let (Some(id), Some(token)) = (field("install_id", 32), field("token", 64)) else {
            return;
        };
        let body = format!(
            r#"{{"protocol":2,"event":"succeeded","install_id":"{id}","token":"{token}","reason":"desktop"}}"#
        );
        for attempt in 0..10 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(30));
            }
            match crate::winhttp::post_json(REPORT_URL, &body) {
                Ok(()) => return,
                Err(error) if error.downcast_ref::<crate::winhttp::Rejected>().is_some() => return,
                Err(_) => {}
            }
        }
    }

    /// 清掉这次安装留下的东西：暂存目录、启动脚本、计划任务、应答文件。日志留着
    fn finish(&self) {
        note(&format!("finished failed={}", self.failed.len()));
        crate::first_logon::delete_desktop_stage_task();
        remove_answer_files();
        let _ = std::fs::remove_file(self.directory.join(PENDING_FILE_NAME));
        if let Err(error) = crate::first_logon::spawn_cleanup() {
            note(&format!("cleanup: {error:#}"));
        }
    }
}

/// 装一个软件：能静默装的静默装；不能的，或者静默没装上的，打开它的窗口替用户点完
fn install(
    entry: &FirstLogonSoftwarePlanEntry,
    installer: &Path,
    turn: &mut dyn FnMut(),
) -> Result<u32> {
    if let Some(hints) = &entry.auto_install {
        return install_by_window(entry, hints, installer, turn);
    }
    install_silently(entry, installer).or_else(|error| {
        note(&format!(
            "silent install failed: {error:#}; opening its window"
        ));
        let hints = crate::auto_install::Hints::default();
        install_by_window(entry, &hints, installer, turn).map_err(|_| error)
    })
}

#[cfg(windows)]
fn install_by_window(
    entry: &FirstLogonSoftwarePlanEntry,
    hints: &crate::auto_install::Hints,
    installer: &Path,
    turn: &mut dyn FnMut(),
) -> Result<u32> {
    use crate::auto_install::{run, Outcome, Step};
    let same = |name: &str| name.to_lowercase().contains(&entry.name.to_lowercase());
    let mut told = |step: Step| {
        if step == Step::YourTurn {
            turn();
        }
    };
    match run(installer, hints, &same, None, &mut told)? {
        Outcome::Installed => Ok(0),
        Outcome::NotInstalled => bail!("the installer window was closed before it finished"),
        Outcome::Refused(text) => bail!("the installer refused: {text}"),
    }
}

#[cfg(not(windows))]
fn install_by_window(
    _: &FirstLogonSoftwarePlanEntry,
    _: &crate::auto_install::Hints,
    _: &Path,
    _: &mut dyn FnMut(),
) -> Result<u32> {
    bail!("only available on Windows")
}

/// 运行安装程序；1641、3010 表示装好了、要重启
fn install_silently(entry: &FirstLogonSoftwarePlanEntry, installer: &Path) -> Result<u32> {
    let installer_text = installer.display().to_string();
    let program = match entry.program.as_str() {
        "installer" => installer.to_path_buf(),
        "msiexec" => crate::windows_compat::system_directory()?.join("msiexec.exe"),
        other => bail!("unsupported program kind {other}"),
    };
    let arguments = entry
        .arguments
        .iter()
        .map(|argument| installer_argument(argument, &installer_text))
        .collect::<Vec<_>>()
        .join(" ");
    let mut attempt = 0;
    loop {
        attempt += 1;
        let error = match run_hidden(&program, &arguments, INSTALLER_TIMEOUT_MS) {
            Ok(Some(code)) if [0, 1641, 3010].contains(&code) => return Ok(code),
            Ok(Some(code)) => anyhow::anyhow!("installer exit code {code}"),
            // 超时的再来一次多半还是超时
            Ok(None) => bail!("installer timed out"),
            Err(error) => error,
        };
        if attempt >= INSTALL_ATTEMPTS {
            return Err(error);
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

/// 等桌面出现再开始，免得和 Windows 的首次登录动画抢
fn wait_for_desktop() {
    let started = Instant::now();
    while started.elapsed() < DESKTOP_WAIT {
        #[cfg(windows)]
        if matches!(
            crate::first_logon::current_session_shell_process_id(),
            Ok(Some(_))
        ) {
            std::thread::sleep(Duration::from_secs(3));
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(windows)]
fn network_connected() -> bool {
    #[link(name = "wininet")]
    extern "system" {
        fn InternetGetConnectedState(flags: *mut u32, reserved: u32) -> i32;
    }
    let mut flags = 0;
    // SAFETY: `flags` is a live, writable u32; the reserved argument must be zero.
    unsafe { InternetGetConnectedState(&mut flags, 0) != 0 }
}

#[cfg(not(windows))]
fn network_connected() -> bool {
    true
}

/// 应答文件里有账户名和密码，系统装好以后就没有用了。只删我们自己生成的
fn remove_answer_files() {
    let Some(windows) = std::env::var_os("SystemRoot").map(PathBuf::from) else {
        return;
    };
    for relative in [
        r"Panther\unattend.xml",
        r"Panther\unattend-original.xml",
        r"Panther\Unattend\unattend.xml",
        r"System32\Sysprep\unattend.xml",
    ] {
        let path = windows.join(relative);
        let ours = std::fs::read(&path)
            .is_ok_and(|bytes| String::from_utf8_lossy(&bytes).contains("LetRecovery"));
        if ours {
            let _ = std::fs::remove_file(&path);
        }
    }
}

fn note(line: &str) {
    log::info!("[DESKTOP] {line}");
    crate::first_logon::note(&format!("Desktop stage: {line}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("lr-desktop-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }
    fn package(id: &str) -> SelectedSoftwarePackage {
        SelectedSoftwarePackage {
            id: id.into(),
            name: format!("App {id}"),
            download_url: format!("https://example.com/{id}.exe"),
            filename: format!("{id}.exe"),
            silent_command: "\"{installer}\" /S".into(),
            requires_admin: true,
            auto_install: None,
            sha256: None,
        }
    }

    #[test]
    fn configuration_survives_the_trip_through_the_install_file() {
        let mut stage = DesktopStage::new("ja-JP");
        stage.deferred_software = vec![package("a")];
        stage.software_list = "微信\nChrome".into();
        stage.keep_folder = r"Tools\LetRecovery".into();
        assert_eq!(
            DesktopStage::decode(&stage.encode().unwrap()).unwrap(),
            stage
        );
        assert!(DesktopStage::default().is_empty() && !stage.is_empty());
        for bad in [r"..\Windows", r"C:\x", r"a\\b", "a/b"] {
            stage.keep_folder = bad.into();
            assert!(
                DesktopStage::decode(&stage.encode().unwrap()).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn every_text_exists_in_every_language() {
        for language in [
            "zh-CN", "zh-TW", "en-US", "ja-JP", "ko-KR", "fr-FR", "de-DE", "??",
        ] {
            for item in [Text::Waiting, Text::Installing, Text::SoftwareListName] {
                assert!(!text(language, item).is_empty());
            }
        }
        assert_eq!(text("en-US", Text::Installed), "Installed");
        assert_eq!(text("de-DE", Text::Installed), "Installiert");
    }

    #[test]
    fn deferred_software_is_added_once_and_keeps_its_address() {
        let directory = folder("work");
        assert!(Work::read(&directory).packages.is_empty());
        let mut stage = DesktopStage::new("zh-CN");
        stage.deferred_software = vec![package("a"), package("b")];
        std::fs::write(
            directory.join(FILE_NAME),
            serde_json::to_vec(&stage).unwrap(),
        )
        .unwrap();
        let plan: serde_json::Value =
            serde_json::from_slice(&first_logon_plan_bytes(&[package("b")]).unwrap()).unwrap();
        let config = FirstLogonConfig {
            schema: crate::first_logon_runner::CONFIG_SCHEMA,
            software_plan: plan,
            ..FirstLogonConfig::default()
        };
        std::fs::write(
            directory.join(crate::first_logon_runner::CONFIG_FILE_NAME),
            config.to_bytes().unwrap(),
        )
        .unwrap();
        let work = Work::read(&directory);
        let list: Vec<(&str, bool)> = work
            .packages
            .iter()
            .map(|package| (package.entry.id.as_str(), package.url.is_some()))
            .collect();
        // b 已经带进来了，不用再下载
        assert_eq!(list, [("b", false), ("a", true)]);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn finished_software_is_remembered_across_restarts() {
        let directory = folder("state");
        let worker = Worker {
            directory: directory.clone(),
            status: Arc::default(),
            work: Work::default(),
            failed: Vec::new(),
        };
        assert_eq!(worker.count_run(), 1);
        worker.remember("done a");
        assert_eq!(worker.count_run(), 2);
        assert!(worker.state().contains(&"done a".to_owned()));
        std::fs::remove_dir_all(directory).unwrap();
    }
}
