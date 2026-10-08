use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// 归档目录。自定义目录绝不自动创建：卸载的盘符或挂载点上 create_dir_all
/// 会悄悄写到错误的磁盘，所以缺失时必须报错。
#[derive(Debug, PartialEq)]
pub enum ArchiveDir {
    Default(PathBuf),
    Custom(PathBuf),
}

impl ArchiveDir {
    /// 返回可写入的目录：默认目录按需创建，自定义目录必须已存在。
    pub fn prepare(&self) -> Result<&Path, String> {
        match self {
            ArchiveDir::Default(path) => {
                fs::create_dir_all(path).map_err(|e| format!("创建归档目录失败：{e}"))?;
                Ok(path)
            }
            ArchiveDir::Custom(path) => {
                if path.is_dir() {
                    Ok(path)
                } else {
                    Err(format!("归档文件夹不可用：{}", path.display()))
                }
            }
        }
    }
}

pub fn resolve(custom: &str, app_data_dir: &Path) -> ArchiveDir {
    let custom = custom.trim();
    if custom.is_empty() {
        ArchiveDir::Default(app_data_dir.join("archive"))
    } else {
        ArchiveDir::Custom(PathBuf::from(custom))
    }
}

const LABEL_PATH_MAX_CHARS: usize = 36;

fn truncate_middle(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    let head = max_chars / 2;
    let tail = max_chars - 1 - head;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

pub fn set_menu_label(custom: &str, failed: bool) -> String {
    let custom = custom.trim();
    let shown = if custom.is_empty() {
        "默认".to_string()
    } else {
        truncate_middle(custom, LABEL_PATH_MAX_CHARS)
    };
    if failed {
        format!("设置归档文件夹…（{shown}）（设置失败，请重试）")
    } else {
        format!("设置归档文件夹…（{shown}）")
    }
}

pub fn timestamp_now() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string()
}

/// 写入一份归档。同名文件已存在时追加 `-2`、`-3`，绝不覆盖已有归档。
pub fn write_entry(dir: &Path, stamp: &str, text: &str) -> Result<PathBuf, String> {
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
            Err(e) => return Err(format!("创建归档文件失败（{}）：{e}", dir.display())),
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
    fn writes_exact_text_under_timestamp_name() {
        let dir = unique_dir("archive");
        fs::create_dir_all(&dir).unwrap();
        let path = write_entry(&dir, "2026-10-07_09-30-05", "第一行\n第二行 ").unwrap();
        assert_eq!(path, dir.join("2026-10-07_09-30-05.txt"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "第一行\n第二行 ");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn collision_gets_numeric_suffix_and_keeps_existing_content() {
        let dir = unique_dir("archive-collide");
        fs::create_dir_all(&dir).unwrap();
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

    #[test]
    fn empty_or_blank_custom_resolves_to_default_under_app_data() {
        let base = Path::new("/data/app");
        assert_eq!(resolve("", base), ArchiveDir::Default(PathBuf::from("/data/app/archive")));
        assert_eq!(resolve("  ", base), ArchiveDir::Default(PathBuf::from("/data/app/archive")));
        assert_eq!(resolve("/mnt/notes", base), ArchiveDir::Custom(PathBuf::from("/mnt/notes")));
    }

    #[test]
    fn default_dir_is_created_on_prepare() {
        let base = unique_dir("archive-default");
        let target = resolve("", &base);
        let dir = target.prepare().unwrap().to_path_buf();
        assert_eq!(dir, base.join("archive"));
        assert!(dir.is_dir());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn missing_custom_dir_is_an_error_and_is_not_created() {
        let base = unique_dir("archive-missing");
        let missing = base.join("gone");
        let target = resolve(missing.to_str().unwrap(), &base);
        assert_eq!(
            target.prepare().unwrap_err(),
            format!("归档文件夹不可用：{}", missing.display())
        );
        assert!(!missing.exists());
        assert!(!base.exists());
    }

    #[test]
    fn existing_custom_dir_is_used_as_is() {
        let base = unique_dir("archive-custom");
        fs::create_dir_all(&base).unwrap();
        let target = resolve(base.to_str().unwrap(), &base);
        assert_eq!(target.prepare().unwrap(), base.as_path());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn truncate_middle_keeps_short_text_and_shortens_long_text() {
        assert_eq!(truncate_middle("D:\\Notes", 36), "D:\\Notes");
        assert_eq!(truncate_middle("abcdefghij", 5), "ab…ij");
        assert_eq!(truncate_middle("abcdefghij", 6), "abc…ij");
        assert_eq!(truncate_middle("归档文件夹的路径很长很长", 7), "归档文…长很长");
    }

    #[test]
    fn menu_label_shows_default_custom_truncated_and_failed() {
        assert_eq!(set_menu_label("", false), "设置归档文件夹…（默认）");
        assert_eq!(set_menu_label("D:\\Notes", false), "设置归档文件夹…（D:\\Notes）");
        assert_eq!(
            set_menu_label("/home/someone/documents/projects/notes/archive-folder", false),
            "设置归档文件夹…（/home/someone/docu…es/archive-folder）"
        );
        assert_eq!(
            set_menu_label("", true),
            "设置归档文件夹…（默认）（设置失败，请重试）"
        );
    }
}
