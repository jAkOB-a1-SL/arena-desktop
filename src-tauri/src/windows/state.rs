pub const MIN_RUNTIME_MAJOR: u32 = 120;

pub fn supported(version: &str) -> bool {
    version
        .split('.')
        .next()
        .and_then(|major| major.parse::<u32>().ok())
        .is_some_and(|major| major >= MIN_RUNTIME_MAJOR)
}

#[derive(Debug, PartialEq)]
pub struct Bounds {
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

pub fn bounds(width: i32, height: i32, toolbar: u32, dpi: u32) -> Option<Bounds> {
    if width < 2 || toolbar == 0 || dpi == 0 {
        return None;
    }
    let top = i32::try_from((u64::from(toolbar) * u64::from(dpi)).div_ceil(96)).ok()?;
    let height = height.checked_sub(top)?;
    (height > 1).then_some(Bounds { top, width, height })
}

#[derive(Default)]
pub struct Navigation {
    active: Option<u64>,
    pub loaded: bool,
}

impl Navigation {
    pub fn loading(&self) -> bool {
        self.active.is_some()
    }

    pub fn start(&mut self, id: u64) {
        self.active = Some(id);
    }

    pub fn stop(&mut self) {
        self.active = None;
    }

    pub fn finish(&mut self, id: u64, success: bool, canceled: bool) -> Option<bool> {
        if self.active != Some(id) {
            return None;
        }
        self.stop();
        self.loaded = success || (canceled && self.loaded);
        Some(self.loaded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_runtime_before_creating_the_shell() {
        assert!(supported("120.0.1.0"));
        assert!(supported("135.1.2.3"));
        assert!(!supported("119.9.9.9"));
        assert!(!supported("unknown"));
    }

    #[test]
    fn toolbar_scales_and_view_fills_remaining_client_area() {
        for (dpi, top) in [(96, 53), (120, 67), (144, 80), (192, 106)] {
            assert_eq!(
                bounds(1713, 900, 53, dpi),
                Some(Bounds {
                    top,
                    width: 1713,
                    height: 900 - top
                })
            );
        }
        assert_eq!(bounds(0, 0, 53, 96), None);
        assert_eq!(bounds(640, 54, 53, 96), None);
        assert_eq!(bounds(640, 480, u32::MAX, 192), None);
    }

    #[test]
    fn stop_and_superseded_completions_cannot_replace_current_state() {
        let mut nav = Navigation::default();
        nav.start(1);
        nav.start(2);
        assert_eq!(nav.finish(1, false, true), None);
        assert!(nav.loading());
        nav.stop();
        assert_eq!(nav.finish(2, true, false), None);
        assert!(!nav.loading());
        nav.start(3);
        assert_eq!(nav.finish(3, false, false), Some(false));
        nav.start(4);
        assert_eq!(nav.finish(4, true, false), Some(true));
        nav.start(5);
        assert_eq!(nav.finish(5, false, true), Some(true));
    }
}
