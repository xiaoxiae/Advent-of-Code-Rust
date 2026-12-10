use crate::util::Day;
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, VecDeque};

pub struct D10;
crate::register!(D10);

/// (grid, robot starts, shelters)
type Region = (Vec<Vec<char>>, Vec<(usize, usize)>, Vec<(usize, usize)>);

fn parse(input: &str) -> Vec<Region> {
    input
        .trim()
        .split("\n\n")
        .map(|block| {
            let grid: Vec<Vec<char>> = block
                .lines()
                .map(|l| l.trim_end().chars().collect())
                .collect();
            let (mut starts, mut ends) = (vec![], vec![]);

            for (y, row) in grid.iter().enumerate() {
                for (x, &c) in row.iter().enumerate() {
                    match c {
                        '@' => starts.push((x, y)),
                        'S' => ends.push((x, y)),
                        _ => {}
                    }
                }
            }

            (grid, starts, ends)
        })
        .collect()
}

/// The state after a broadcast move (dx, dy), sorted because the robots are interchangeable
fn next_state(
    grid: &Vec<Vec<char>>,
    state: &Vec<(usize, usize)>,
    (dx, dy): (isize, isize),
) -> Vec<(usize, usize)> {
    state
        .iter()
        .map(
            |&(x, y)| match (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy)) {
                (nx, ny) if grid[ny][nx] == '#' => (x, y),
                next => next,
            },
        )
        .sorted()
        .collect()
}

/// List of distances from each robot to its shelter (and fill the distance grid for patrt 2)
fn distances_to_shelters(grid: &Vec<Vec<char>>, ends: &Vec<(usize, usize)>) -> Vec<Vec<usize>> {
    let mut dist = vec![vec![usize::MAX; grid[0].len()]; grid.len()];
    let mut queue = VecDeque::new();

    for &(x, y) in ends {
        dist[y][x] = 0;
        queue.push_back((x, y));
    }

    while let Some((x, y)) = queue.pop_front() {
        for (nx, ny) in [(x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)] {
            if grid[ny][nx] != '#' && dist[ny][nx] == usize::MAX {
                dist[ny][nx] = dist[y][x] + 1;
                queue.push_back((nx, ny));
            }
        }
    }

    dist
}

/// Fewest steps until every robot is a shelter
fn broadcast_distances_to_shelters(
    grid: &Vec<Vec<char>>,
    starts: &Vec<(usize, usize)>,
    ends: &Vec<(usize, usize)>,
) -> usize {
    let dist = distances_to_shelters(grid, ends);

    // heuristic: the largest of the robots' maze distances to their nearest shelter
    // it works for obvious reasons
    let heuristic =
        |state: &Vec<(usize, usize)>| state.iter().map(|&(x, y)| dist[y][x]).max().unwrap();

    let mut start = starts.clone();
    start.sort();

    let mut seen = HashSet::new();
    let mut heap = BinaryHeap::from([Reverse((heuristic(&start), 0, start))]);

    while let Some(Reverse((_, g, state))) = heap.pop() {
        if !seen.insert(state.clone()) {
            continue;
        }

        if state.iter().all(|&(x, y)| grid[y][x] == 'S') {
            return g;
        }

        for dir in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            let next = next_state(grid, &state, dir);

            if !seen.contains(&next) {
                heap.push(Reverse((g + 1 + heuristic(&next), g + 1, next)));
            }
        }
    }

    unreachable!()
}

impl Day for D10 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let regions = parse(input);

        let mut product = 1;
        for (grid, starts, ends) in &regions {
            let dist = distances_to_shelters(grid, ends);
            let sum: usize = starts.iter().map(|&(x, y)| dist[y][x]).sum();
            product *= sum;
        }

        Some(product.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let regions = parse(input);

        let mut product = 1;
        for (grid, starts, ends) in &regions {
            product *= broadcast_distances_to_shelters(grid, starts, ends);
        }

        Some(product.to_string())
    }
}
