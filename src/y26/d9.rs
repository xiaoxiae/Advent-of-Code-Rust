use crate::util::Day;
use std::collections::VecDeque;

pub struct D9;
crate::register!(D9);

/// Offsets for up, down, left, right; direction `i` is bit `1 << i`, its opposite is `i ^ 1`.
const DIRS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

#[derive(Clone, Copy, PartialEq)]
struct Tile {
    ch: char,
    mask: u8, // directions this tile connects to (1/2/4/8)
    print_time: usize,
}

#[rustfmt::skip]
const TILES: [Tile; 8] = [
    Tile { ch: '#', mask: 0b0000, print_time: 0 },
    Tile { ch: '.', mask: 0b0000, print_time: 0 },
    Tile { ch: '|', mask: 0b0011, print_time: 2 },
    Tile { ch: '-', mask: 0b1100, print_time: 3 },
    Tile { ch: 'F', mask: 0b1010, print_time: 5 },
    Tile { ch: '7', mask: 0b0110, print_time: 7 },
    Tile { ch: 'L', mask: 0b1001, print_time: 11 },
    Tile { ch: 'J', mask: 0b0101, print_time: 13 },
];

/// The bit of direction `i` in a mask.
fn bit(i: usize) -> u8 {
    1 << i
}

/// The direction opposite to `i`.
fn opposite(i: usize) -> usize {
    i ^ 1
}

const OBSTRUCTION: Tile = TILES[0];
const DAMAGED: Tile = TILES[1];

impl Tile {
    fn from_char(c: char) -> Tile {
        *TILES.iter().find(|t| t.ch == c).unwrap()
    }

    /// The trace connecting exactly the directions in `mask`.
    fn from_mask(mask: u8) -> Tile {
        *TILES[2..].iter().find(|t| t.mask == mask).unwrap()
    }

    /// Whether this tile connects in direction `i`.
    fn connects(self, i: usize) -> bool {
        self.mask & bit(i) != 0
    }

    /// The first direction this tile connects to.
    fn first(self) -> usize {
        self.mask.trailing_zeros() as usize
    }

    /// The direction this tile connects to besides `i`.
    fn other(self, i: usize) -> usize {
        (self.mask & !bit(i)).trailing_zeros() as usize
    }
}

/// The board as `grid[y][x]`.
fn parse(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.trim_end().chars().map(Tile::from_char).collect())
        .collect()
}

/// The position next to (y, x) in direction `i`, if it is on the board.
fn neighbour(grid: &Vec<Vec<Tile>>, y: usize, x: usize, i: usize) -> Option<(usize, usize)> {
    let (dx, dy) = DIRS[i];
    let (ny, nx) = (y.checked_add_signed(dy)?, x.checked_add_signed(dx)?);
    grid.get(ny)?.get(nx)?;
    Some((ny, nx))
}

fn partially_repair(grid: &mut Vec<Vec<Tile>>) {
    loop {
        let mut placed = false;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] != DAMAGED {
                    continue;
                }

                // forced = neighbours already connecting to us
                // empty = blocked spaces (damage / border)
                let (mut forced, mut empty) = (0u8, 0u8);

                for i in 0..4 {
                    let Some((ny, nx)) = neighbour(grid, y, x, i) else {
                        continue;
                    };
                    let neighbour = grid[ny][nx];

                    if neighbour == DAMAGED {
                        empty |= bit(i);
                    } else if neighbour.connects(opposite(i)) {
                        forced |= bit(i);
                    }
                }

                let mask = if forced.count_ones() == 2 {
                    forced
                } else if (forced | empty).count_ones() == 2 {
                    forced | empty
                } else {
                    continue;
                };

                grid[y][x] = Tile::from_mask(mask);
                placed = true;
            }
        }

        if !placed {
            break;
        }
    }
}

fn get_print_time(grid: &Vec<Vec<Tile>>) -> usize {
    let mut total = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, t) in row.iter().enumerate() {
            total += t.print_time * (1 + y + 1000 * x);
        }
    }
    total
}

/// Whether shape at (y, x) agrees with all neighbouring tiles placed so far.
fn fits(grid: &Vec<Vec<Tile>>, y: usize, x: usize, shape: Tile) -> bool {
    (0..4).all(|i| {
        let wanted = shape.connects(i);

        match neighbour(grid, y, x, i).map(|(ny, nx)| grid[ny][nx]) {
            None => !wanted,
            Some(t) if t == OBSTRUCTION => !wanted,
            Some(t) if t == DAMAGED => true,
            Some(t) => t.connects(opposite(i)) == wanted,
        }
    })
}

/// Groups of damaged tiles (the solution has groups of broken islands)
fn pockets(grid: &Vec<Vec<Tile>>) -> Vec<Vec<(usize, usize)>> {
    let mut seen: Vec<Vec<bool>> = grid.iter().map(|row| vec![false; row.len()]).collect();
    let mut pockets = vec![];

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] != DAMAGED || seen[y][x] {
                continue;
            }

            seen[y][x] = true;
            let mut pocket = vec![];
            let mut queue = VecDeque::from([(y, x)]);

            while let Some((y, x)) = queue.pop_front() {
                pocket.push((y, x));

                for i in 0..4 {
                    if let Some((ny, nx)) = neighbour(grid, y, x, i) {
                        if grid[ny][nx] == DAMAGED && !seen[ny][nx] {
                            seen[ny][nx] = true;
                            queue.push_back((ny, nx));
                        }
                    }
                }
            }

            pockets.push(pocket);
        }
    }

    pockets
}

/// Walk a cycle, returning len if it's a cycle, otherwise None
fn cycle_len(grid: &Vec<Vec<Tile>>, (y, x): (usize, usize)) -> Option<usize> {
    let (mut cy, mut cx) = (y, x);
    let mut out = grid[y][x].first();
    let mut len = 1;

    loop {
        let (ny, nx) = neighbour(grid, cy, cx, out)?;
        let back = opposite(out);

        if !grid[ny][nx].connects(back) {
            return None;
        }

        if (ny, nx) == (y, x) {
            return Some(len);
        }

        out = grid[ny][nx].other(back);
        (cy, cx) = (ny, nx);
        len += 1;
    }
}

/// Recursively try all options that fill the pocket
/// We modify it, but record all options since some pockets are ambiguous
fn fill(
    grid: &mut Vec<Vec<Tile>>,
    pocket: &Vec<(usize, usize)>,
    i: usize,
    total: usize,
    solutions: &mut Vec<Vec<Tile>>,
) {
    if i == pocket.len() {
        if pocket
            .iter()
            .all(|&p| cycle_len(grid, p).map_or(true, |len| len == total))
        {
            solutions.push(pocket.iter().map(|&(y, x)| grid[y][x]).collect());
        }
        return;
    }

    let (y, x) = pocket[i];

    for shape in &TILES[2..] {
        if fits(grid, y, x, *shape) {
            grid[y][x] = *shape;
            fill(grid, pocket, i + 1, total, solutions);
        }
    }

    grid[y][x] = DAMAGED;
}

/// Some pockets are ambiguous by themselves, but concrete when we put all
/// We just recursively try all options here again, skipping if this creates a shorter cycle
fn combine(
    grid: &mut Vec<Vec<Tile>>,
    ambiguous: &Vec<(Vec<(usize, usize)>, Vec<Vec<Tile>>)>,
    i: usize,
    start: (usize, usize),
    total: usize,
) -> bool {
    if i == ambiguous.len() {
        return cycle_len(grid, start) == Some(total);
    }

    let (pocket, solutions) = &ambiguous[i];

    for solution in solutions {
        for (&(y, x), &t) in pocket.iter().zip(solution) {
            grid[y][x] = t;
        }

        // if this shorts, then we need to try something else
        let closes_short_loop = pocket
            .iter()
            .any(|&p| cycle_len(grid, p).is_some_and(|len| len != total));

        if !closes_short_loop && combine(grid, ambiguous, i + 1, start, total) {
            return true;
        }
    }

    for &(y, x) in pocket {
        grid[y][x] = DAMAGED;
    }

    false
}

impl Day for D9 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let mut grid = parse(input);
        partially_repair(&mut grid);

        Some(get_print_time(&grid).to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let mut grid = parse(input);
        partially_repair(&mut grid);

        let total = grid.iter().flatten().filter(|&&t| t != OBSTRUCTION).count();

        // pockets with several valid fills
        let mut ambiguous = vec![];

        for pocket in pockets(&grid) {
            let mut solutions = vec![];
            fill(&mut grid, &pocket, 0, total, &mut solutions);

            if solutions.len() != 1 {
                ambiguous.push((pocket, solutions));
                continue;
            }

            for (&(y, x), &t) in pocket.iter().zip(&solutions[0]) {
                grid[y][x] = t;
            }
        }

        let start = (0..grid.len())
            .flat_map(|y| (0..grid[y].len()).map(move |x| (y, x)))
            .find(|&(y, x)| grid[y][x] != OBSTRUCTION)
            .unwrap();

        combine(&mut grid, &ambiguous, 0, start, total);

        Some(get_print_time(&grid).to_string())
    }
}
