use crate::util::Day;

pub struct D22;
crate::register!(D22);

type Cell = [(i64, i64); 3];

fn parse(input: &str) -> Vec<(bool, Cell)> {
    input
        .trim()
        .lines()
        .map(|line| {
            let (status, ranges) = line.split_once(' ').unwrap();
            let ranges: Vec<(i64, i64)> = ranges
                .split(',')
                .map(|range| {
                    let (a, b) = range[2..].split_once("..").unwrap();
                    (a.parse().unwrap(), b.parse::<i64>().unwrap() + 1)
                })
                .collect();
            (status == "on", [ranges[0], ranges[1], ranges[2]])
        })
        .collect()
}

enum Node {
    Leaf(bool),
    Split([i64; 3], Box<[Node; 8]>),
}

fn split(cell: Cell, at: [i64; 3]) -> [Cell; 8] {
    std::array::from_fn(|c| {
        std::array::from_fn(|i| {
            let (lo, hi) = cell[i];
            if c >> i & 1 == 0 {
                (lo, at[i])
            } else {
                (at[i], hi)
            }
        })
    })
}

impl Node {
    fn set(&mut self, cell: Cell, query: Cell, on: bool) {
        if (0..3).any(|i| query[i].1 <= cell[i].0 || cell[i].1 <= query[i].0) {
            return;
        }

        // empty octants may as well be on, so that the parent can merge
        let empty = cell.iter().any(|(lo, hi)| lo == hi);
        if empty || (0..3).all(|i| query[i].0 <= cell[i].0 && cell[i].1 <= query[i].1) {
            *self = Node::Leaf(on);
            return;
        }

        if let Node::Leaf(value) = *self {
            if value == on {
                return;
            }

            // split on the query's faces that are inside the cell
            let at = std::array::from_fn(|i| {
                let (lo, hi) = cell[i];
                [query[i].0, query[i].1]
                    .into_iter()
                    .find(|&face| lo < face && face < hi)
                    .unwrap_or(lo)
            });
            *self = Node::Split(at, Box::new(std::array::from_fn(|_| Node::Leaf(value))));
        }

        if let Node::Split(at, children) = self {
            for (child, cell) in children.iter_mut().zip(split(cell, *at)) {
                child.set(cell, query, on);
            }

            // merge if all children are on
            if children
                .iter()
                .all(|child| matches!(child, Node::Leaf(value) if *value == on))
            {
                *self = Node::Leaf(on);
            }
        }
    }

    /// The number of on cubes within the node's `cell`
    fn count(&self, cell: Cell) -> i64 {
        match self {
            Node::Leaf(false) => 0,
            Node::Leaf(true) => cell.iter().map(|(lo, hi)| hi - lo).product(),
            Node::Split(at, children) => children
                .iter()
                .zip(split(cell, *at))
                .map(|(child, cell)| child.count(cell))
                .sum(),
        }
    }
}

/// The number of on cubes after all the steps
fn count_on(steps: &Vec<(bool, Cell)>) -> i64 {
    let everything = std::array::from_fn(|i| {
        let lo = steps.iter().map(|(_, cell)| cell[i].0).min().unwrap();
        let hi = steps.iter().map(|(_, cell)| cell[i].1).max().unwrap();
        (lo, hi)
    });

    let mut root = Node::Leaf(false);
    for (on, cell) in steps {
        root.set(everything, *cell, *on);
    }

    root.count(everything)
}

impl Day for D22 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        // clip to the initialization region
        let steps = parse(input)
            .into_iter()
            .map(|(on, cell)| (on, cell.map(|(a, b)| (a.max(-50), b.min(51)))))
            .filter(|(_, cell)| cell.iter().all(|(a, b)| a < b))
            .collect();

        Some(count_on(&steps).to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        Some(count_on(&parse(input)).to_string())
    }
}
