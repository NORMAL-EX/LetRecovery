//! Image application is the only imaging operation allowed to drive the PE
//! capacity ladder. Code domains and operation stages must survive both engines.
use std::{fmt, io};

use super::{cancellation_requested, WimEngine, WIM_OPERATION_CANCELLED};
use std::sync::{atomic::AtomicBool, Arc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyStep {
    Initialize,
    Open,
    Configure,
    RegisterProgress,
    LoadImage,
    BindResources,
    Extract,
    CloseImage,
    CloseFile,
}

impl ApplyStep {
    pub fn name(self) -> &'static str {
        match self {
            Self::Initialize => "initialize",
            Self::Open => "open",
            Self::Configure => "configure",
            Self::RegisterProgress => "register_progress",
            Self::LoadImage => "load_image",
            Self::BindResources => "bind_resources",
            Self::Extract => "extract",
            Self::CloseImage => "close_image",
            Self::CloseFile => "close_file",
        }
    }
}

#[derive(Debug)]
pub enum ApplyError {
    Setup {
        engine: WimEngine,
        step: ApplyStep,
        detail: String,
    },
    Win32 {
        step: ApplyStep,
        source: io::Error,
    },
    Wimlib {
        step: ApplyStep,
        code: i32,
        detail: String,
    },
    Cancelled(Option<Box<Self>>),
    Fallback {
        first: Box<Self>,
        last: Box<Self>,
    },
    Cleanup {
        primary: Box<Self>,
        cleanup: Box<Self>,
    },
}

impl ApplyError {
    pub fn initialize(engine: WimEngine, detail: String) -> Self {
        Self::Setup {
            engine,
            step: ApplyStep::Initialize,
            detail,
        }
    }

    pub(crate) fn resources(detail: String) -> Self {
        Self::Setup {
            engine: WimEngine::Libwim,
            step: ApplyStep::BindResources,
            detail,
        }
    }

    pub(crate) fn win32(step: ApplyStep) -> Self {
        Self::Win32 {
            step,
            source: io::Error::last_os_error(),
        }
    }

    pub(crate) fn closed(
        result: Result<(), Self>,
        success: bool,
        step: ApplyStep,
    ) -> Result<(), Self> {
        if success {
            return result;
        }
        let cleanup = Self::win32(step);
        Err(match result {
            Ok(()) => cleanup,
            Err(primary) => Self::Cleanup {
                primary: Box::new(primary),
                cleanup: Box::new(cleanup),
            },
        })
    }

    /// WIMApplyImage returns BOOL and a Win32 last-error code on failure.
    /// winerror.h: ERROR_HANDLE_DISK_FULL = 39, ERROR_DISK_FULL = 112.
    /// In wimlib 1.14.5, 39 means NOMEM; 72 only means WRITE. Neither
    /// establishes capacity exhaustion. Earlier attempts are evidence only.
    pub fn is_target_full(&self) -> bool {
        match self {
            Self::Win32 {
                step: ApplyStep::Extract,
                source,
            } => matches!(source.raw_os_error(), Some(39 | 112)),
            Self::Fallback { last, .. } => last.is_target_full(),
            _ => false,
        }
    }

    pub fn is_cancelled(&self) -> bool {
        match self {
            Self::Cancelled(_) => true,
            Self::Win32 { source, .. } => source.raw_os_error() == Some(1223),
            Self::Wimlib {
                code: crate::wimlib::WIMLIB_ERR_ABORTED_BY_PROGRESS,
                ..
            } => true,
            Self::Fallback { last, .. } => last.is_cancelled(),
            Self::Cleanup { primary, .. } => primary.is_cancelled(),
            _ => false,
        }
    }
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setup {
                engine,
                step,
                detail,
            } => write!(
                f,
                "engine={} step={} cause={detail}",
                engine.name(),
                step.name()
            ),
            Self::Win32 { step, source } => {
                write!(f, "engine=wimgapi step={}", step.name())?;
                if let Some(code) = source.raw_os_error() {
                    write!(f, " win32={code}")?;
                }
                write!(f, " cause={source}")
            }
            Self::Wimlib { step, code, detail } => write!(
                f,
                "engine=libwim step={} wimlib={code} cause={detail}",
                step.name()
            ),
            Self::Cancelled(None) => f.write_str(WIM_OPERATION_CANCELLED),
            Self::Cancelled(Some(source)) => write!(f, "{WIM_OPERATION_CANCELLED}: {source}"),
            Self::Fallback { first, last } => write!(f, "primary=[{first}] fallback=[{last}]"),
            Self::Cleanup { primary, cleanup } => {
                write!(f, "primary=[{primary}] cleanup=[{cleanup}]")
            }
        }
    }
}

impl std::error::Error for ApplyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Win32 { source, .. } => Some(source),
            Self::Cancelled(Some(error))
            | Self::Cleanup { primary: error, .. }
            | Self::Fallback { last: error, .. } => Some(error.as_ref()),
            _ => None,
        }
    }
}

pub(super) fn with_fallback(
    cancel: Option<&Arc<AtomicBool>>,
    primary: impl FnOnce() -> Result<(), ApplyError>,
    fallback: impl FnOnce() -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    if cancellation_requested(cancel) {
        return Err(ApplyError::Cancelled(None));
    }
    // A late request prevents another write, but it is not evidence that the
    // active engine aborted. Preserve the result it actually returned.
    let first = match primary() {
        Ok(()) => return Ok(()),
        Err(e) if e.is_cancelled() || cancellation_requested(cancel) => return Err(e),
        Err(e) => e,
    };
    log::warn!("event=image.apply_fallback cause={first}");
    if cancellation_requested(cancel) {
        return Err(first);
    }
    fallback().map_err(|last| ApplyError::Fallback {
        first: Box::new(first),
        last: Box::new(last),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api(step: ApplyStep, code: i32) -> ApplyError {
        ApplyError::Win32 {
            step,
            source: io::Error::from_raw_os_error(code),
        }
    }
    fn lib(code: i32) -> ApplyError {
        ApplyError::Wimlib {
            step: ApplyStep::Extract,
            code,
            detail: "failed to write data; os error 112; 磁盘空间不足".into(),
        }
    }

    #[test]
    fn only_the_last_actual_application_can_authorize_a_capacity_retry() {
        for code in [39, 112] {
            assert!(api(ApplyStep::Extract, code).is_target_full());
            assert!(!lib(code).is_target_full());
            for step in [
                ApplyStep::Open,
                ApplyStep::LoadImage,
                ApplyStep::CloseImage,
                ApplyStep::CloseFile,
                ApplyStep::RegisterProgress,
            ] {
                assert!(!api(step, code).is_target_full());
            }
        }
        for code in [5, 72, 76, 1223] {
            assert!(!lib(code).is_target_full());
        }
        let full = || Err(api(ApplyStep::Extract, 112));
        let write = || Err(lib(72));
        let first = with_fallback(None, full, write).unwrap_err();
        assert!(!first.is_target_full());
        let message = first.to_string();
        assert!(message.contains("win32=112") && message.contains("wimlib=72"));
        assert!(with_fallback(None, write, full)
            .unwrap_err()
            .is_target_full());
        assert!(!ApplyError::Cleanup {
            primary: Box::new(api(ApplyStep::Extract, 112)),
            cleanup: Box::new(api(ApplyStep::CloseImage, 5))
        }
        .is_target_full());
    }

    #[test]
    fn cancellation_never_starts_another_engine() {
        for e in [
            lib(76),
            api(ApplyStep::Extract, 1223),
            ApplyError::Cancelled(None),
        ] {
            assert!(
                with_fallback(None, || Err(e), || panic!("unexpected fallback"))
                    .unwrap_err()
                    .is_cancelled()
            );
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let error = with_fallback(
            Some(&cancel),
            || {
                cancel.store(true, std::sync::atomic::Ordering::SeqCst);
                Err(lib(72))
            },
            || panic!("unexpected fallback"),
        )
        .unwrap_err();
        assert!(!error.is_cancelled());
        assert!(error.to_string().contains("wimlib=72"));
    }
}
