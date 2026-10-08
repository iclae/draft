//! 编辑区字号：在固定档位之间放大/缩小。

pub const FONT_SIZE_STEPS: [u16; 10] = [12, 13, 14, 15, 16, 18, 20, 24, 28, 32];
/// 与 styles.css 中 `#editor` 原来的 15px 一致。
pub const FONT_SIZE_DEFAULT: u16 = 15;
pub const FONT_SIZE_MIN: u16 = FONT_SIZE_STEPS[0];
pub const FONT_SIZE_MAX: u16 = FONT_SIZE_STEPS[FONT_SIZE_STEPS.len() - 1];

/// 离 `v` 最近的档位下标；与两侧距离相同时取较小的一档。
fn nearest_index(v: u16) -> usize {
    FONT_SIZE_STEPS
        .iter()
        .enumerate()
        .min_by_key(|(_, step)| step.abs_diff(v))
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// 读取时把任意数值吸附到最近的档位（超出范围即取两端）。
pub fn normalize_font_size(v: u16) -> u16 {
    FONT_SIZE_STEPS[nearest_index(v)]
}

/// 先吸附到最近档位，再移动 `delta` 档，到两端为止。
pub fn step_font_size(current: u16, delta: i8) -> u16 {
    let last = FONT_SIZE_STEPS.len() as i32 - 1;
    let index = (nearest_index(current) as i32 + i32::from(delta)).clamp(0, last);
    FONT_SIZE_STEPS[index as usize]
}

pub fn menu_label(size: u16) -> String {
    format!("字体大小（{size}）")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_a_step() {
        assert!(FONT_SIZE_STEPS.contains(&FONT_SIZE_DEFAULT));
        assert!(FONT_SIZE_STEPS.windows(2).all(|w| w[0] < w[1]));
        assert_eq!((FONT_SIZE_MIN, FONT_SIZE_MAX), (12, 32));
    }

    #[test]
    fn steps_move_one_slot() {
        assert_eq!(step_font_size(15, 1), 16);
        assert_eq!(step_font_size(16, 1), 18);
        assert_eq!(step_font_size(24, 1), 28);
        assert_eq!(step_font_size(15, -1), 14);
        assert_eq!(step_font_size(18, -1), 16);
        assert_eq!(step_font_size(15, 0), 15);
    }

    #[test]
    fn steps_clamp_at_ends() {
        assert_eq!(step_font_size(32, 1), 32);
        assert_eq!(step_font_size(12, -1), 12);
        assert_eq!(step_font_size(28, 5), 32);
        assert_eq!(step_font_size(13, -5), 12);
        assert_eq!(step_font_size(15, i8::MAX), 32);
        assert_eq!(step_font_size(15, i8::MIN), 12);
    }

    #[test]
    fn off_table_values_snap_before_stepping() {
        // 17 与 16、18 等距，取较小的 16。
        assert_eq!(step_font_size(17, 1), 18);
        assert_eq!(step_font_size(17, -1), 15);
        assert_eq!(step_font_size(23, 1), 28);
        assert_eq!(step_font_size(40, -1), 28);
        assert_eq!(step_font_size(0, 1), 13);
    }

    #[test]
    fn normalize_snaps_and_clamps() {
        for step in FONT_SIZE_STEPS {
            assert_eq!(normalize_font_size(step), step);
        }
        assert_eq!(normalize_font_size(17), 16);
        assert_eq!(normalize_font_size(19), 18);
        assert_eq!(normalize_font_size(23), 24);
        assert_eq!(normalize_font_size(0), 12);
        assert_eq!(normalize_font_size(11), 12);
        assert_eq!(normalize_font_size(33), 32);
        assert_eq!(normalize_font_size(u16::MAX), 32);
    }

    #[test]
    fn menu_label_shows_px() {
        assert_eq!(menu_label(15), "字体大小（15）");
        assert_eq!(menu_label(32), "字体大小（32）");
    }
}
