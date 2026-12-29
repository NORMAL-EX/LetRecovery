use super::*;

impl WimlibManager {
    /// 捕获/备份目录到 WIM/ESD（compression：2=LZX 普通 WIM；3=LZMS 走 solid=ESD）
    /// 若目标文件已存在则追加镜像（overwrite）。
    pub fn capture_image(
        &self,
        source_dir: &str,
        image_file: &str,
        name: &str,
        description: &str,
        compression: u32,
        progress_tx: Option<Sender<WimProgress>>,
    ) -> Result<(), String> {
        let append = Path::new(image_file).exists();
        let _prio = HighPriorityGuard::new();

        let wim = if append {
            self.open(image_file)?
        } else {
            let mut w: WIMStruct = null_mut();
            let ctype = if compression == 3 {
                WIMLIB_COMPRESSION_TYPE_LZMS
            } else if compression == 0 {
                WIMLIB_COMPRESSION_TYPE_NONE
            } else {
                WIMLIB_COMPRESSION_TYPE_LZX
            };
            let rc = unsafe { (self.create_new_wim)(ctype, &mut w) };
            if rc != WIMLIB_ERR_SUCCESS {
                return Err(self.error_message(rc));
            }
            w
        };

        let mut ctx = Box::new(ProgressCtx {
            tx: progress_tx,
            last: 255,
            status_prefix: "备份镜像中",
            cancel: None,
        });
        unsafe {
            (self.register_progress)(
                wim,
                progress_callback,
                &mut *ctx as *mut ProgressCtx as *mut c_void,
            );
        }

        let result = (|| {
            // 添加镜像（使用 Windows 默认捕获配置排除 pagefile 等）
            let wsource = to_wide(source_dir);
            let wname = to_wide(name);
            let rc = unsafe {
                (self.add_image)(
                    wim,
                    wsource.as_ptr(),
                    if name.is_empty() {
                        null_mut()
                    } else {
                        wname.as_ptr()
                    },
                    null_mut(),
                    WIMLIB_ADD_FLAG_WINCONFIG,
                )
            };
            if rc != WIMLIB_ERR_SUCCESS {
                return Err(self.error_message(rc));
            }
            if !description.is_empty() {
                let mut info = WimInfo::default();
                let rc = unsafe { (self.get_wim_info)(wim, &mut info) };
                if rc != WIMLIB_ERR_SUCCESS || info.image_count == 0 {
                    return Err(if rc == WIMLIB_ERR_SUCCESS {
                        "captured WIM contains no image to describe".to_owned()
                    } else {
                        self.error_message(rc)
                    });
                }
                let property_name = to_wide("DESCRIPTION");
                let property_value = to_wide(description);
                let rc = unsafe {
                    (self.set_image_property)(
                        wim,
                        info.image_count as c_int,
                        property_name.as_ptr(),
                        property_value.as_ptr(),
                    )
                };
                if rc != WIMLIB_ERR_SUCCESS {
                    return Err(self.error_message(rc));
                }
            }

            let solid = compression == 3;
            if append {
                let flags = if solid { WIMLIB_WRITE_FLAG_SOLID } else { 0 };
                let rc = unsafe { (self.overwrite)(wim, flags, optimal_threads()) };
                if rc != WIMLIB_ERR_SUCCESS {
                    return Err(self.error_message(rc));
                }
            } else {
                let wpath = to_wide(image_file);
                let flags = if solid {
                    WIMLIB_WRITE_FLAG_SOLID | WIMLIB_WRITE_FLAG_REBUILD
                } else {
                    0
                };
                let rc = unsafe {
                    (self.write)(
                        wim,
                        wpath.as_ptr(),
                        WIMLIB_ALL_IMAGES,
                        flags,
                        optimal_threads(),
                    )
                };
                if rc != WIMLIB_ERR_SUCCESS {
                    return Err(self.error_message(rc));
                }
            }
            Ok(())
        })();

        unsafe { (self.free_wim)(wim) };
        drop(ctx);
        result
    }

    /// 往**已存在** WIM 的第 `image` 个镜像注入一个本地文件，再覆盖写回（wimlib_overwrite）。
    ///
    /// - `wim_path`：要修改的 WIM 文件路径
    /// - `image`：镜像序号（1 起；PE 的 boot.wim 通常注入第 1 个可引导镜像）
    /// - `src_file`：本地源文件路径
    /// - `dest_in_wim`：镜像内目标绝对路径（如 `"\\LR_BitLockerKeys.txt"`）
    ///
    /// 用途：把 BitLocker 恢复密钥文件打包进 PE 的 boot.wim，使 PE 启动后可直接读取。
    pub fn add_file_to_image(
        &self,
        wim_path: &str,
        image: i32,
        src_file: &str,
        dest_in_wim: &str,
    ) -> Result<(), String> {
        let wim = self.open(wim_path)?;
        let result = (|| {
            let wsrc = to_wide(src_file);
            let wdest = to_wide(dest_in_wim);
            let cmd = WimlibUpdateCommandAdd {
                op: WIMLIB_UPDATE_OP_ADD,
                add: WimlibAddCommand {
                    fs_source_path: wsrc.as_ptr(),
                    wim_target_path: wdest.as_ptr(),
                    config_file: std::ptr::null(),
                    add_flags: 0,
                },
            };
            let rc = unsafe {
                (self.update_image)(
                    wim,
                    image as c_int,
                    &cmd as *const WimlibUpdateCommandAdd as *const c_void,
                    1,
                    0,
                )
            };
            if rc != WIMLIB_ERR_SUCCESS {
                return Err(self.error_message(rc));
            }
            let rc = unsafe { (self.overwrite)(wim, 0, optimal_threads()) };
            if rc != WIMLIB_ERR_SUCCESS {
                return Err(self.error_message(rc));
            }
            Ok(())
        })();
        unsafe { (self.free_wim)(wim) };
        result
    }

    /// 把已有 WIM 分割为 SWM 分卷
    pub fn split_wim(
        &self,
        wim_path: &str,
        swm_path: &str,
        part_size_mb: u64,
    ) -> Result<(), String> {
        let wim = self.open(wim_path)?;
        let _prio = HighPriorityGuard::new();
        let wswm = to_wide(swm_path);
        let part_size = part_size_mb.saturating_mul(1024 * 1024);
        let rc = unsafe { (self.split)(wim, wswm.as_ptr(), part_size, 0) };
        unsafe { (self.free_wim)(wim) };
        if rc != WIMLIB_ERR_SUCCESS {
            return Err(self.error_message(rc));
        }
        Ok(())
    }

    /// 读取镜像信息（解析 wimlib 提供的 XML）
    pub fn get_image_info(&self, image_file: &str) -> Result<Vec<ImageInfo>, String> {
        let wim = self.open(image_file)?;
        let mut buf: *mut c_void = null_mut();
        let mut size: usize = 0;
        let rc = unsafe { (self.get_xml_data)(wim, &mut buf, &mut size) };
        if rc != WIMLIB_ERR_SUCCESS || buf.is_null() || size == 0 {
            unsafe { (self.free_wim)(wim) };
            return Err(self.error_message(rc));
        }
        // XML 为 UTF-16LE（带 BOM），size 为字节数
        let xml = unsafe {
            let bytes = std::slice::from_raw_parts(buf as *const u8, size);
            decode_utf16le(bytes)
        };
        unsafe { (self.free_wim)(wim) };

        let images = parse_image_info_from_xml(&xml?);
        if images.is_empty() {
            return Err("未解析到镜像信息".to_string());
        }
        Ok(images)
    }

    /// 判断镜像某卷是否包含指定路径（替代挂载查目录结构）。
    /// 用 iterate_dir_tree 的返回码判断：成功=存在，PATH_DOES_NOT_EXIST=不存在。
    pub fn image_contains_path(
        &self,
        image_file: &str,
        index: u32,
        path_in_image: &str,
    ) -> Result<bool, String> {
        let wim = self.open(image_file)?;
        if image_file.to_ascii_lowercase().ends_with(".swm") {
            if let Err(error) = self.reference_swm_enumerated(wim, image_file) {
                unsafe { (self.free_wim)(wim) };
                return Err(error);
            }
        }
        let wpath = to_wide(path_in_image);
        let rc = unsafe {
            (self.iterate_dir_tree)(
                wim,
                index as c_int,
                wpath.as_ptr(),
                0,
                noop_iterate_cb,
                null_mut(),
            )
        };
        unsafe { (self.free_wim)(wim) };
        if rc == WIMLIB_ERR_SUCCESS {
            Ok(true)
        } else if rc == WIMLIB_ERR_PATH_DOES_NOT_EXIST {
            Ok(false)
        } else {
            Err(self.error_message(rc))
        }
    }

    /// 校验镜像是否为有效 Windows 系统（检查 \Windows\System32\ntdll.dll 是否存在）
    pub fn verify_windows_image(&self, image_file: &str, index: u32) -> Result<bool, String> {
        self.image_contains_path(image_file, index, "\\Windows\\System32\\ntdll.dll")
    }

    /// 一次打开、批量判断镜像某卷是否包含其中任意一条路径（任一命中即 true）。
    /// 仅读元数据资源、不挂载，适合廉价探测内置应答文件等，避免多次开关 WIM。
    pub fn image_contains_any_path(
        &self,
        image_file: &str,
        index: u32,
        paths: &[&str],
    ) -> Result<bool, String> {
        let wim = self.open(image_file)?;
        if image_file.to_ascii_lowercase().ends_with(".swm") {
            if let Err(error) = self.reference_swm_enumerated(wim, image_file) {
                unsafe { (self.free_wim)(wim) };
                return Err(error);
            }
        }
        let mut found = false;
        for p in paths {
            let wpath = to_wide(p);
            let rc = unsafe {
                (self.iterate_dir_tree)(
                    wim,
                    index as c_int,
                    wpath.as_ptr(),
                    0,
                    noop_iterate_cb,
                    null_mut(),
                )
            };
            if rc == WIMLIB_ERR_SUCCESS {
                found = true;
                break;
            } else if rc == WIMLIB_ERR_PATH_DOES_NOT_EXIST {
                continue;
            } else {
                unsafe { (self.free_wim)(wim) };
                return Err(self.error_message(rc));
            }
        }
        unsafe { (self.free_wim)(wim) };
        Ok(found)
    }

    /// 从镜像中仅提取若干路径到目标目录（用于离线读取 ntdll.dll 版本等）
    pub fn extract_paths(
        &self,
        image_file: &str,
        index: u32,
        target_dir: &str,
        paths: &[&str],
    ) -> Result<(), String> {
        self.extract_paths_to(image_file, index, Path::new(target_dir), paths)
    }

    /// Keep the destination's native UTF-16 path intact, including unpaired units.
    pub fn extract_paths_to(
        &self,
        image_file: &str,
        index: u32,
        target_dir: &Path,
        paths: &[&str],
    ) -> Result<(), String> {
        let wim = self.open(image_file)?;
        if image_file.to_ascii_lowercase().ends_with(".swm") {
            if let Err(error) = self.reference_swm_enumerated(wim, image_file) {
                unsafe { (self.free_wim)(wim) };
                return Err(error);
            }
        }
        let wtarget = path_to_wide(target_dir);
        let wpaths: Vec<Vec<u16>> = paths.iter().map(|p| to_wide(p)).collect();
        let ptrs: Vec<*const u16> = wpaths.iter().map(|v| v.as_ptr()).collect();
        let rc = unsafe {
            (self.extract_paths)(
                wim,
                index as c_int,
                wtarget.as_ptr(),
                ptrs.as_ptr(),
                ptrs.len(),
                0,
            )
        };
        unsafe { (self.free_wim)(wim) };
        if rc != WIMLIB_ERR_SUCCESS {
            return Err(self.error_message(rc));
        }
        Ok(())
    }
}

// 同上：不在 Drop 中调用 wimlib_global_cleanup。

/// UTF-16LE 字节数组（可能带 BOM）解码为 String
fn decode_utf16le(data: &[u8]) -> Result<String, String> {
    if !data.len().is_multiple_of(2) {
        return Err("WIM metadata has an incomplete UTF-16LE unit".to_owned());
    }
    let start = if data.len() >= 2 && data[0] == 0xFF && data[1] == 0xFE {
        2
    } else {
        0
    };
    let mut units = Vec::with_capacity((data.len() - start) / 2);
    let mut i = start;
    while i + 1 < data.len() {
        units.push(u16::from_le_bytes([data[i], data[i + 1]]));
        i += 2;
    }
    while units.last() == Some(&0) {
        units.pop();
    }
    String::from_utf16(&units).map_err(|error| format!("invalid WIM UTF-16LE metadata: {error}"))
}
