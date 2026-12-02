use crate::util::Day;
use rustc_hash::FxHashMap as HashMap;

pub struct D2;
crate::register!(D2);

impl Day for D2 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let mut position = 0usize;

        const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
        let pattern_indexes =
            HashMap::from(PATTERN.iter().enumerate().map(|(a, b)| (*b, a)).collect());

        for char in input.trim().chars() {
            let local_position = position % PATTERN.len();
            let next_local_position = *pattern_indexes.get(&char).unwrap();

            if local_position < next_local_position {
                // simple add
                position += next_local_position.wrapping_sub(local_position);
            } else {
                // first get to the end of local coordinates, then add next_local_position
                position += PATTERN.len().wrapping_sub(local_position) + next_local_position;
            }
        }

        Some(position.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let mut position = 0usize;

        const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
        let pattern_indexes =
            HashMap::from(PATTERN.iter().enumerate().map(|(a, b)| (*b, a)).collect());

        let mut remaining_chars = [0usize; PATTERN.len()];
        for char in input.trim().chars() {
            remaining_chars[*pattern_indexes.get(&char).unwrap()] += 1;
        }

        for _ in 0..input.len() {
            let local_position = position % PATTERN.len();

            // find the best possible character by going left
            for i in 0..PATTERN.len() {
                let index = (PATTERN.len() + local_position - i) % PATTERN.len();

                if remaining_chars[index] != 0 {
                    remaining_chars[index] -= 1;
                    position += PATTERN.len() - i;
                    break;
                }
            }
        }

        Some(position.to_string())
    }
}
