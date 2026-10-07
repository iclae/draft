use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub fn dir_path(app_data_dir: PathBuf) -> PathBuf {
    app_data_dir.join("archive")
}

pub fn timestamp_now() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string()
}

/// 写入一份归档。同名文件已存在时追加 `-2`、`-3`，绝不覆盖已有归档。
pub fn write_entry(dir: &Path, stamp: &str, text: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("创建归档目录失败：{e}"))?;
    for n in 1u32.. {
        let name = if n == 1 {
            format!("{stamp}.txt")
        } else {
            format!("{stamp}-{n}.txt")
        };
        let path = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                return match file.write_all(text.as_bytes()).and_then(|_| file.sync_all()) {
                    Ok(()) => Ok(path),
                    Err(e) => {
                        drop(file);
                        let _ = fs::remove_file(&path);
                        Err(format!("写入归档文件失败：{e}"))
                    }
                };
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("创建归档文件失败：{e}")),
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "draft-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ))
    }

    #[test]
    fn writes_exact_text_under_timestamp_name_and_creates_dir() {
        let dir = unique_dir("archive").join("archive");
        let path = write_entry(&dir, "2026-10-07_09-30-05", "第一行\n第二行 ").unwrap();
        assert_eq!(path, dir.join("2026-10-07_09-30-05.txt"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "第一行\n第二行 ");
        let _ = fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn collision_gets_numeric_suffix_and_keeps_existing_content() {
        let dir = unique_dir("archive-collide");
        let first = write_entry(&dir, "2026-10-07_09-30-05", "旧归档").unwrap();
        let second = write_entry(&dir, "2026-10-07_09-30-05", "新归档").unwrap();
        let third = write_entry(&dir, "2026-10-07_09-30-05", "第三份").unwrap();
        assert_eq!(second, dir.join("2026-10-07_09-30-05-2.txt"));
        assert_eq!(third, dir.join("2026-10-07_09-30-05-3.txt"));
        assert_eq!(fs::read_to_string(&first).unwrap(), "旧归档");
        assert_eq!(fs::read_to_string(&second).unwrap(), "新归档");
        assert_eq!(fs::read_to_string(&third).unwrap(), "第三份");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn timestamp_has_filename_shape() {
        let stamp = timestamp_now();
        let b = stamp.as_bytes();
        assert_eq!(b.len(), 19);
        assert_eq!((b[4], b[7], b[10], b[13], b[16]), (b'-', b'-', b'_', b'-', b'-'));
    }
}
