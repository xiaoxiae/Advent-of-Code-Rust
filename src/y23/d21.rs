use crate::util::Day;
use std::collections::VecDeque;

pub struct D21;
crate::register!(D21);

fn parse(input: &str) -> (Vec<Vec<u8>>, (usize, usize)) {
    let maze: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let y = maze.iter().position(|row| row.contains(&b'S')).unwrap();
    let x = maze[y].iter().position(|&c| c == b'S').unwrap();
    (maze, (x, y))
}

/// Number of plots reachable from a position within a single copy of the maze
fn reach(maze: &Vec<Vec<u8>>, start: (usize, usize), steps: usize) -> usize {
    let mut distance = vec![vec![usize::MAX; maze[0].len()]; maze.len()];
    distance[start.1][start.0] = 0;
    let mut queue = VecDeque::from([start]);
    let mut total = 0;
    while let Some((x, y)) = queue.pop_front() {
        let d = distance[y][x];
        if d % 2 == steps % 2 {
            total += 1;
        }
        if d == steps {
            continue;
        }
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if maze
                .get(ny)
                .and_then(|row| row.get(nx))
                .is_some_and(|&c| c != b'#')
                && distance[ny][nx] == usize::MAX
            {
                distance[ny][nx] = d + 1;
                queue.push_back((nx, ny));
            }
        }
    }
    total
}

impl Day for D21 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let (maze, start) = parse(input);
        Some(reach(&maze, start, 64).to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let (maze, start) = parse(input);
        let steps = 26501365;
        let size = maze.len();
        let (mid, end) = (size / 2, size - 1);

        // blocks from the starting one to the tips of the diamond
        let n = (steps - mid) / size;

        // full blocks: 4d of them at block distance d (1 for d = 0), flipping with d
        let (mut same, mut flipped) = (0, 0);
        for d in 0..n {
            let blocks = if d == 0 { 1 } else { 4 * d };
            if d % 2 == 0 {
                same += blocks
            } else {
                flipped += blocks
            }
        }

        let full = same * reach(&maze, start, 2 * size + steps % 2)
            + flipped * reach(&maze, start, 2 * size + 1 - steps % 2);

        // tips: entered from the middle of an edge
        let tips: usize = [(mid, end), (mid, 0), (0, mid), (end, mid)]
            .into_iter()
            .map(|entry| reach(&maze, entry, end))
            .sum();

        // diagonals: entered from a corner, n small pieces and n - 1 large ones
        let diagonals: usize = [(0, 0), (end, 0), (0, end), (end, end)]
            .into_iter()
            .map(|entry| {
                n * reach(&maze, entry, mid - 1) + (n - 1) * reach(&maze, entry, end + mid)
            })
            .sum();

        Some((full + tips + diagonals).to_string())
    }
}
