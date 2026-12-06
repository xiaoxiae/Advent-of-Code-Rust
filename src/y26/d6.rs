use std::collections::VecDeque;

use crate::util::Day;
use bimap::BiHashMap;
use glam::I64Vec2;
use itertools::Itertools;
use rustc_hash::FxBuildHasher;
use rustc_hash::FxHashMap as HashMap;
use rustc_hash::FxHashSet as HashSet;

pub struct D6;
crate::register!(D6);

fn parse(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::default();

    for (vertex, neighbours) in input
        .split_whitespace()
        .map(|row| row.split('-').collect_tuple().unwrap())
        .map(|(v, neighbours)| (v, neighbours.split(',').collect::<HashSet<&str>>()))
    {
        let v = vertex.parse::<usize>().unwrap();
        for neighbour in neighbours {
            let w = neighbour.parse::<usize>().unwrap();

            graph.entry(v).or_default().insert(w);
            graph.entry(w).or_default().insert(v);
        }
    }

    graph
}

type BiMap = BiHashMap<usize, (isize, isize), FxBuildHasher, FxBuildHasher>;

fn untangle(input: &str) -> (usize, BiMap) {
    let graph = parse(input);

    // it's a square, so just find a corner (and also count )
    let mut corner = None;
    let mut edge_vertices = 0;
    for (v, neighbours) in graph.iter() {
        if neighbours.len() == 2 {
            corner = Some(v);
        }

        if neighbours.len() == 2 || neighbours.len() == 3 {
            edge_vertices += 1;
        }
    }

    let size = edge_vertices / 4 + 1;

    let mut layout: BiHashMap<usize, (isize, isize), FxBuildHasher, FxBuildHasher> =
        BiHashMap::default();
    layout.insert(*corner.unwrap(), (0, 0));

    let mut queue = VecDeque::default();
    queue.push_back(*corner.unwrap());

    // go through all vertices by diagonals
    while let Some(v) = queue.pop_front() {
        let &(x, y) = layout.get_by_left(&v).unwrap();

        // go along the diagonal: k = 0 is right, k = 1 is up,...
        let mut k = 0;

        // if we're at the end, lay out up
        if x == size as isize - 1 {
            k += 1;
        }

        if layout.contains_right(&(x + 1 - k, y + k)) {
            k += 1;
        }

        // first lay out vertices that don't mess with the next queued vertex's neighbours
        let next = queue.front().map(|n| &graph[n]);
        for w in graph[&v]
            .iter()
            .copied()
            .filter(|w| !layout.contains_left(w)) // skip laid outs
            .sorted_by_key(|w| next.is_some_and(|n| n.contains(w)))
        {
            layout.insert(w, (x + 1 - k, y + k));
            queue.push_back(w);
            k += 1;
        }
    }

    (size, layout)
}

impl Day for D6 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let (size, layout) = untangle(input);

        let mid = (size / 2) as isize;
        Some(layout.get_by_right(&(mid, mid)).unwrap().to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let (size, layout) = untangle(input);

        let rv1 = I64Vec2::new(47, 30);
        let rv2 = I64Vec2::new(29, 59);
        let rv3 = I64Vec2::new(56, 35);

        let &(x1, y1) = layout.get_by_left(&1).unwrap();
        let &(x2, y2) = layout.get_by_left(&2).unwrap();
        let &(x3, y3) = layout.get_by_left(&3).unwrap();
        let v1 = I64Vec2::new(x1 as i64, y1 as i64);
        let v2 = I64Vec2::new(x2 as i64, y2 as i64);
        let v3 = I64Vec2::new(x3 as i64, y3 as i64);

        let &(xp, yp) = layout.get_by_left(&2026).unwrap();
        let position = I64Vec2::new(xp as i64, yp as i64);

        // find the flip/rotation A that maps the layout onto the real correct one
        let (c0, c1) = [I64Vec2::X, I64Vec2::Y, I64Vec2::NEG_X, I64Vec2::NEG_Y]
            .iter()
            .flat_map(|&c0| [(c0, c0.perp()), (c0, -c0.perp())])
            .find(|&(c0, c1)| {
                // all points need to match
                let a = |p: I64Vec2| c0 * p.x + c1 * p.y;
                a(v2 - v1) == rv2 - rv1 && a(v3 - v1) == rv3 - rv1
            })
            .unwrap();

        let t = rv1 - (c0 * v1.x + c1 * v1.y);
        let real_position = c0 * position.x + c1 * position.y + t;

        Some(format!("{},{}", real_position.x, real_position.y))
    }
}
