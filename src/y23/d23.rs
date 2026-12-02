use std::collections::BinaryHeap;

use rustc_hash::FxHashMap as HashMap;

use crate::util::Day;

pub struct D23;
crate::register!(D23);

type Point = (usize, usize);

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn neighbours(grid: &[&[u8]], r: usize, c: usize) -> Vec<Point> {
    let (rows, cols) = (grid.len() as isize, grid[0].len() as isize);
    let mut out = Vec::new();
    for (dr, dc) in DIRS {
        let (nr, nc) = (r as isize + dr, c as isize + dc);
        if nr >= 0 && nc >= 0 && nr < rows && nc < cols && grid[nr as usize][nc as usize] != b'#' {
            out.push((nr as usize, nc as usize));
        }
    }
    out
}

fn outgoing(grid: &[&[u8]], r: usize, c: usize, ignore_slopes: bool) -> Vec<Point> {
    let (rows, cols) = (grid.len() as isize, grid[0].len() as isize);
    let dirs: &[(isize, isize)] = match grid[r][c] {
        b'^' if !ignore_slopes => &[(-1, 0)],
        b'v' if !ignore_slopes => &[(1, 0)],
        b'<' if !ignore_slopes => &[(0, -1)],
        b'>' if !ignore_slopes => &[(0, 1)],
        _ => &DIRS,
    };
    let mut out = Vec::new();
    for &(dr, dc) in dirs {
        let (nr, nc) = (r as isize + dr, c as isize + dc);
        if nr >= 0 && nc >= 0 && nr < rows && nc < cols && grid[nr as usize][nc as usize] != b'#' {
            out.push((nr as usize, nc as usize));
        }
    }
    out
}

fn parse(
    input: &str,
    ignore_slopes: bool,
) -> (
    HashMap<Point, Vec<(Point, usize)>>,
    HashMap<Point, usize>,
    Point,
    Point,
) {
    let grid: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let rows = grid.len();

    let start = (0, grid[0].iter().position(|&t| t == b'.').unwrap());
    let end = (
        rows - 1,
        grid[rows - 1].iter().position(|&t| t == b'.').unwrap(),
    );

    // Collect the nodes we keep: start, end, and all crossroads. Each gets a
    // stable integer ID so a `usize` bitmask can track which are visited.
    let mut ids: HashMap<Point, usize> = HashMap::default();
    let add = |ids: &mut HashMap<Point, usize>, p: Point| {
        let next = ids.len();
        ids.entry(p).or_insert(next);
    };
    add(&mut ids, start);
    add(&mut ids, end);
    for (r, line) in grid.iter().enumerate() {
        for (c, &tile) in line.iter().enumerate() {
            if tile != b'#' && neighbours(&grid, r, c).len() > 2 {
                add(&mut ids, (r, c));
            }
        }
    }

    // From every node, follow each corridor until it reaches the next node.
    let mut graph: HashMap<Point, Vec<(Point, usize)>> = HashMap::default();
    for &node in ids.keys() {
        for first in outgoing(&grid, node.0, node.1, ignore_slopes) {
            let mut prev = node;
            let mut cur = first;
            let mut dist = 1;

            loop {
                if ids.contains_key(&cur) {
                    graph.entry(node).or_default().push((cur, dist));
                    break;
                }

                // In a corridor there is exactly one way forward (excluding the
                // tile we came from). Zero means a slope blocked us — dead end.
                let mut next: Vec<Point> = outgoing(&grid, cur.0, cur.1, ignore_slopes)
                    .into_iter()
                    .filter(|&p| p != prev)
                    .collect();

                if next.len() != 1 {
                    break;
                }

                prev = cur;
                cur = next.pop().unwrap();
                dist += 1;
            }
        }
    }

    (graph, ids, start, end)
}

fn solve(
    graph: &HashMap<Point, Vec<(Point, usize)>>,
    ids: &HashMap<Point, usize>,
    current: Point,
    end: Point,
    visited: usize,
    walked: usize,
) -> usize {
    if current == end {
        return walked;
    }

    let neighbours = graph.get(&current);

    if neighbours.is_none() {
        return 0;
    }

    let mut max_walked = 0;
    for neighbour in neighbours.unwrap() {
        let neighbour_id = ids[&neighbour.0];

        if (visited & (1usize << neighbour_id)) != 0 {
            continue;
        }

        max_walked = max_walked.max(solve(
            graph,
            ids,
            neighbour.0,
            end,
            visited | (1usize << neighbour_id),
            walked + neighbour.1,
        ));
    }

    max_walked
}

impl Day for D23 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let (graph, ids, start, end) = parse(input, false);

        Some(solve(&graph, &ids, start, end, 0, 0).to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let (graph, ids, start, end) = parse(input, true);

        Some(solve(&graph, &ids, start, end, 0, 0).to_string())
    }
}
