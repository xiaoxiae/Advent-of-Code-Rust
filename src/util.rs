pub trait Day: Send + Sync {
    fn solve_part1(&self, _: &str) -> Option<String> {
        None
    }

    fn solve_part2(&self, _: &str) -> Option<String> {
        None
    }

    fn solve_part3(&self, _: &str) -> Option<String> {
        None
    }
}

/// A day registered through `crate::register!`; year and day are read from the module path.
pub struct DayEntry {
    pub module: &'static str,
    pub make: fn() -> Box<dyn Day>,
}

inventory::collect!(DayEntry);

#[macro_export]
macro_rules! register {
    ($day:ident) => {
        inventory::submit! {
            $crate::util::DayEntry {
                module: module_path!(),
                make: || Box::new($day),
            }
        }
    };
}

