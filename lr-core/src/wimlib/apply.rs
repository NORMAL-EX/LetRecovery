use super::*;

impl WimlibManager {
    /// 以 WOF 紧凑文件释放镜像（“压缩释放”，需要 Windows 10 及以上的目标系统）。
    pub fn apply_image_compact(
        &self,
        image_file: &str,
        exact_resource_files: Option<&[PathBuf]>,
        target_dir: &str,
        index: u32,
        mode: CompactMode,
        progress_tx: Option<Sender<WimProgress>>,
    ) -> Result<(), ApplyError> {
        let resources = match exact_resource_files {
            Some(files) if image_file.to_ascii_lowercase().ends_with(".swm") => Some(files),
            _ => None,
        };
        self.apply_image_internal(
            image_file,
            resources,
            target_dir,
            index,
            progress_tx,
            None,
            mode.extract_flag(),
        )
    }

    /// 释放/应用镜像到目录（与 wimgapi::WimManager::apply_image 等价）
    pub fn apply_image(
        &self,
        image_file: &str,
        target_dir: &str,
        index: u32,
        progress_tx: Option<Sender<WimProgress>>,
    ) -> Result<(), ApplyError> {
        self.apply_image_cancellable(image_file, target_dir, index, progress_tx, None)
    }

    pub fn apply_image_cancellable(
        &self,
        image_file: &str,
        target_dir: &str,
        index: u32,
        progress_tx: Option<Sender<WimProgress>>,
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<(), ApplyError> {
        if image_file.to_lowercase().ends_with(".swm") {
            let exact_resources =
                crate::install_source_lock::enumerate_install_image_set(Path::new(image_file))
                    .map_err(ApplyError::resources)?;
            return self.apply_image_internal(
                image_file,
                Some(&exact_resources),
                target_dir,
                index,
                progress_tx,
                cancel,
                0,
            );
        }
        self.apply_image_internal(image_file, None, target_dir, index, progress_tx, cancel, 0)
    }

    /// Apply a split WIM using only an authenticated, ordered list of exact resource files.
    /// No wildcard expansion is performed by wimlib.
    pub fn apply_image_with_exact_swm_resources(
        &self,
        image_file: &str,
        exact_resource_files: &[PathBuf],
        target_dir: &str,
        index: u32,
        progress_tx: Option<Sender<WimProgress>>,
    ) -> Result<(), ApplyError> {
        self.apply_image_internal(
            image_file,
            Some(exact_resource_files),
            target_dir,
            index,
            progress_tx,
            None,
            0,
        )
    }

    // 镜像路径、可选卷名、目标目录、索引、进度、取消标志和解压选项各自独立，合并成结构体只会多一层转手。
    #[allow(clippy::too_many_arguments)]
    fn apply_image_internal(
        &self,
        image_file: &str,
        exact_resource_files: Option<&[PathBuf]>,
        target_dir: &str,
        index: u32,
        progress_tx: Option<Sender<WimProgress>>,
        cancel: Option<Arc<AtomicBool>>,
        extract_flags: c_int,
    ) -> Result<(), ApplyError> {
        if cancel
            .as_ref()
            .is_some_and(|cancel| cancel.load(Ordering::SeqCst))
        {
            return Err(ApplyError::Cancelled(None));
        }
        let resources = if image_file.to_ascii_lowercase().ends_with(".swm") {
            Some(exact_resource_files.ok_or_else(|| {
                ApplyError::resources("split WIM apply requires an exact resource list".into())
            })?)
        } else {
            None
        };
        let wim = self.open_detailed(image_file)?;
        let _prio = HighPriorityGuard::new();

        // 安装进度回调
        let mut ctx = Box::new(ProgressCtx {
            tx: progress_tx,
            last: 255,
            status_prefix: "释放镜像中",
            cancel,
        });
        unsafe {
            (self.register_progress)(
                wim,
                progress_callback,
                &mut *ctx as *mut ProgressCtx as *mut c_void,
            );
        }

        // SWM: reference only the exact paths selected by the caller or by the shared strict
        // enumerator. Never let wimlib expand a directory glob behind the authenticated set.
        if let Some(exact_resource_files) = resources {
            if let Err(e) = self.reference_swm_exact(wim, image_file, exact_resource_files) {
                unsafe { (self.free_wim)(wim) };
                return Err(e);
            }
        }

        let wtarget = to_wide(target_dir);
        let rc =
            unsafe { (self.extract_image)(wim, index as c_int, wtarget.as_ptr(), extract_flags) };
        unsafe { (self.free_wim)(wim) };
        drop(ctx);

        if rc != WIMLIB_ERR_SUCCESS {
            return Err(self.native_failure(ApplyStep::Extract, rc));
        }
        Ok(())
    }

    fn reference_swm_exact(
        &self,
        wim: WIMStruct,
        first_part: &str,
        exact_resource_files: &[PathBuf],
    ) -> Result<(), ApplyError> {
        validate_parts(first_part, exact_resource_files).map_err(ApplyError::resources)?;
        if exact_resource_files.len() <= 1 {
            return Ok(());
        }
        let wide = exact_resource_files[1..]
            .iter()
            .map(|path| path_to_wide(path))
            .collect::<Vec<_>>();
        let paths = wide.iter().map(|path| path.as_ptr()).collect::<Vec<_>>();
        let rc = unsafe {
            (self.reference_resource_files)(wim, paths.as_ptr(), paths.len() as c_uint, 0, 0)
        };
        if rc != WIMLIB_ERR_SUCCESS {
            return Err(self.native_failure(ApplyStep::BindResources, rc));
        }
        Ok(())
    }

    pub(super) fn reference_swm_enumerated(
        &self,
        wim: WIMStruct,
        first_part: &str,
    ) -> Result<(), String> {
        let exact_resources =
            crate::install_source_lock::enumerate_install_image_set(Path::new(first_part))?;
        self.reference_swm_exact(wim, first_part, &exact_resources)
            .map_err(|error| error.to_string())
    }
}

fn validate_parts(first_part: &str, exact_resource_files: &[PathBuf]) -> Result<(), String> {
    if crate::install_source_lock::install_image_spans_share_directory(exact_resource_files) {
        crate::install_source_lock::verify_exact_install_image_span_paths(
            Path::new(first_part),
            exact_resource_files,
        )?;
    } else {
        // Scattered staging: the parts live on different volumes, so directory enumeration
        // cannot describe the set. The caller's list is the authenticated manifest order and
        // wimlib itself rejects parts with a foreign GUID, wrong part number or wrong count.
        let first = exact_resource_files
            .first()
            .ok_or_else(|| "split WIM apply requires at least one resource file".to_owned())?;
        let expected = std::fs::canonicalize(first)
            .map_err(|error| format!("canonicalize first split WIM part: {error}"))?;
        let actual = std::fs::canonicalize(first_part)
            .map_err(|error| format!("canonicalize selected split WIM part: {error}"))?;
        if expected != actual {
            return Err("the selected split WIM part is not the first authenticated part".into());
        }
        if let Some(missing) = exact_resource_files.iter().find(|path| !path.is_file()) {
            return Err(format!(
                "split WIM part is missing: {:?}",
                missing.as_os_str()
            ));
        }
    }
    Ok(())
}
