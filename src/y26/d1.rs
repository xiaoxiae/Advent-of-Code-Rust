use std::cmp::Reverse;

use crate::util::Day;
use itertools::Itertools;
use rustc_hash::FxHashMap as HashMap;

pub struct D1;
crate::register!(D1);

impl Day for D1 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let mut counts: HashMap<usize, usize> = HashMap::default();
        for num in input
            .split_whitespace()
            .map(|v| v.parse::<usize>().unwrap())
        {
            *counts.entry(num).or_default() += 1;
        }

        let result: usize = counts
            .into_iter()
            .sorted_unstable_by_key(|&(_, count)| Reverse(count))
            .take(3)
            .map(|(id, _)| id)
            .product();

        Some(result.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let mut counts: HashMap<usize, usize> = HashMap::default();
        for num in input
            .split_whitespace()
            .map(|v| v.parse::<usize>().unwrap())
        {
            *counts.entry(num).or_default() += 1;
        }

        let result: usize = counts
            .into_iter()
            .sorted_unstable_by_key(|&(_, count)| count)
            .take(3)
            .map(|(id, _)| id)
            .product();

        Some(result.to_string())
    }
}
