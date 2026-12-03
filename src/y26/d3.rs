use crate::util::Day;

pub struct D3;
crate::register!(D3);

fn is_a_tree(map: &Vec<Vec<char>>, x: usize, y: usize) -> bool {
    if x >= map[0].len() || y >= map.len() {
        return false;
    }

    return map[y][x] == '#';
}

impl Day for D3 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let map = input
            .trim()
            .split_whitespace()
            .map(|row| row.chars().collect())
            .collect::<Vec<Vec<char>>>();

        let mut squares = 0;
        for x in 0..map[0].len() {
            for y in 0..map.len() {
                if !is_a_tree(&map, x, y) {
                    continue;
                }

                let mut d = 1;
                while x + d < map[0].len() && y + d < map.len() {
                    if is_a_tree(&map, x, y + d)
                        && is_a_tree(&map, x + d, y)
                        && is_a_tree(&map, x + d, y + d)
                    {
                        squares += 1;
                    }

                    d += 1;
                }
            }
        }

        Some(squares.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let map = input
            .trim()
            .split_whitespace()
            .map(|row| row.chars().collect())
            .collect::<Vec<Vec<char>>>();

        // for each position, quickly tell us how far away the next tree in that row is
        let mut next_tree_map: Vec<Vec<usize>> = Vec::new();
        for y in 0..map.len() {
            let mut next_tree_index = usize::MAX;
            next_tree_map.push(vec![0; map[0].len()]);

            for x in (0..map[0].len()).rev() {
                next_tree_map[y][x] = next_tree_index - x;

                if is_a_tree(&map, x, y) {
                    next_tree_index = x;
                }
            }
        }

        let mut squares = 0;
        for x in 0..map[0].len() {
            for y in 0..map.len() {
                if !is_a_tree(&map, x, y) {
                    continue;
                }

                // start not rotated!
                let mut dy = 0;
                while y + dy < map.len() {
                    let mut dx = next_tree_map[y + dy][x];

                    while x + dx < map.len() {
                        //
                        //      dx
                        //    #....o
                        //         .  dy
                        //         #   -- going around the square
                        //         .
                        // #       .
                        // .-dy    .  dx
                        // .       .
                        // o....#..o
                        //  -dx -dy

                        if is_a_tree(&map, x + dx, y + dy)
                            && is_a_tree(&map, (x + dx).wrapping_sub(dy), y + dy + dx)
                            && is_a_tree(&map, x.wrapping_sub(dy), y + dx)
                        {
                            squares += 1;
                        }

                        dx += next_tree_map[y + dy][x + dx];
                    }
                    dy += 1;
                }
            }
        }

        Some(squares.to_string())
    }
}
