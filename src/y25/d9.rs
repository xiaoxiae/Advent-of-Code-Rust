use std::collections::HashMap;

use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::util::Day;

pub struct D9;
crate::register!(D9);

impl Day for D9 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let mut coords = FxHashSet::default();

        for line in input.lines() {
            coords.insert(
                line.split(",")
                    .map(|s| s.parse().unwrap())
                    .collect_tuple::<(usize, usize)>()
                    .unwrap(),
            );
        }

        let mut max_area = 0;

        for (x1, y1) in coords.iter() {
            for (x2, y2) in coords.iter() {
                max_area = max_area.max(x1.abs_diff(*x2 + 1) * y1.abs_diff(*y2 + 1));
            }
        }

        Option::from(max_area.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let mut coords = FxHashSet::default();

        for line in input.lines() {
            coords.insert(
                line.split(",")
                    .map(|s| s.parse().unwrap())
                    .collect_tuple::<(usize, usize)>()
                    .unwrap(),
            );
        }

        let mut max_area = 0;

        for (x1, y1) in coords.iter() {
            for (x2, y2) in coords.iter() {}
        }

        Option::from(max_area.to_string())
    }
}
