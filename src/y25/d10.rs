use rayon::iter::ParallelIterator;
use rayon::str::ParallelString;
use rustc_hash::FxHashSet as HashSet;
use std::collections::BinaryHeap;
use std::collections::VecDeque;
use std::u128;

use crate::util::Day;

pub struct D10;
crate::register!(D10);

type BoolState = usize;

const JOLT_BITS: usize = 9; // holds 0..=511 (max value in input: 302)
const JOLT_MASK: u128 = (1 << JOLT_BITS) - 1;
const JOLT_SLOTS: usize = 128 / JOLT_BITS; // 14

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct JoltState(u128);

impl JoltState {
    #[inline]
    fn get(&self, i: usize) -> usize {
        ((self.0 >> (i * JOLT_BITS)) & JOLT_MASK) as usize
    }

    #[inline]
    fn dec(&mut self, i: usize) {
        // caller guarantees the field is > 0, so this can't borrow into the neighbour
        self.0 -= 1 << (i * JOLT_BITS);
    }

    #[inline]
    fn is_zero(&self) -> bool {
        self.0 == 0
    }

    #[inline]
    fn max(&self) -> usize {
        (0..JOLT_SLOTS).map(|i| self.get(i)).max().unwrap_or(0)
    }

    #[inline]
    fn sum(&self) -> usize {
        (0..JOLT_SLOTS).map(|i| self.get(i)).sum()
    }
}

impl FromIterator<usize> for JoltState {
    fn from_iter<I: IntoIterator<Item = usize>>(iter: I) -> Self {
        let mut packed = 0u128;
        for (i, v) in iter.into_iter().enumerate() {
            debug_assert!(i < JOLT_SLOTS && v <= JOLT_MASK as usize);
            packed |= (v as u128) << (i * JOLT_BITS);
        }
        JoltState(packed)
    }
}

impl std::fmt::Debug for JoltState {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_list()
            .entries((0..JOLT_SLOTS).map(|i| self.get(i)))
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct HeapState {
    jolts: JoltState,
    steps: usize,
    heuristic: usize,
    buttons: usize,
}

impl Ord for HeapState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.steps + self.heuristic)
            .cmp(&(other.steps + other.heuristic))
            .reverse()
    }
}

impl PartialOrd for HeapState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

type Operation = usize;
type Buttons = Vec<Operation>;

fn parse_line(line: &str) -> (BoolState, Buttons, JoltState) {
    let mut leds: BoolState = 0;
    let mut operations: Buttons = Vec::new();
    let mut jolts: Buttons = Vec::new();

    let mut parts = line.split_whitespace();

    for (i, c) in parts.next().unwrap().chars().enumerate() {
        if c == '#' {
            // the parentheses is -1
            leds |= 1 << (i - 1)
        }
    }

    for p in parts {
        if p.chars().nth(0) == Some('{') {
            jolts = p
                .split(',')
                .map(|d| {
                    d.chars()
                        .filter(|c| c.is_numeric())
                        .collect::<String>()
                        .parse::<usize>()
                        .unwrap()
                })
                .collect::<Vec<usize>>();
        } else {
            operations.push(
                p.split(',')
                    .map(|d| {
                        d.chars()
                            .filter(|c| c.is_numeric())
                            .collect::<String>()
                            .parse::<usize>()
                            .unwrap()
                    })
                    .fold(0, |a, n| a | (1 << n)),
            );
        }
    }

    (leds, operations, jolts.into_iter().collect())
}

fn solve_1(line: &str) -> usize {
    let (ending, operations, _) = parse_line(line);

    let mut visited: HashSet<usize> = HashSet::default();
    let mut queue: VecDeque<(BoolState, usize, usize)> = VecDeque::new();

    // (state, steps, buttons pushed)
    queue.push_back((0, 0, 0));

    while !queue.is_empty() {
        let (current, steps, buttons) = queue.pop_back().unwrap();

        visited.insert(buttons);

        if current == ending {
            return steps;
        }

        for (i, o) in operations.iter().enumerate() {
            // only flip operations that actually change relevant bits
            if (current ^ ending) & o == 0 {
                continue;
            }

            // only try unflipped buttons
            if buttons & (1 << i) != 0 {
                continue;
            }

            let next = current ^ o;

            queue.push_front((next, steps + 1, buttons | (1 << i)));
        }
    }

    unreachable!()
}

const LP_EPS: f64 = 1e-9;

/// Pivot the tableau on (row, col), making `col` basic in `row`.
fn lp_pivot(t: &mut [Vec<f64>], basis: &mut [usize], row: usize, col: usize) {
    let ncols = t[row].len();
    let p = t[row][col];
    for k in 0..ncols {
        t[row][k] /= p;
    }
    for i in 0..t.len() {
        if i != row {
            let f = t[i][col];
            if f.abs() > LP_EPS {
                for k in 0..ncols {
                    t[i][k] -= f * t[row][k];
                }
            }
        }
    }
    basis[row] = col;
}

/// Primal simplex (Dantzig rule) on a canonical tableau, minimizing
/// `sum_j cost[j] * x_j`. Only columns `0..n_entering` are eligible to enter
/// (used to forbid artificials from re-entering in phase 2).
fn lp_simplex(t: &mut [Vec<f64>], basis: &mut [usize], cost: &[f64], n_entering: usize) {
    let m = t.len();
    if m == 0 {
        return;
    }
    let rhs = t[0].len() - 1;

    for _ in 0..1000 {
        // Entering variable: most negative reduced cost (Dantzig).
        let mut enter = usize::MAX;
        let mut best = -LP_EPS;
        for j in 0..n_entering {
            let mut z = 0.0;
            for i in 0..m {
                z += cost[basis[i]] * t[i][j];
            }
            let reduced = cost[j] - z;
            if reduced < best {
                best = reduced;
                enter = j;
            }
        }
        if enter == usize::MAX {
            return; // optimal
        }

        // Leaving variable: min ratio test.
        let mut leave = usize::MAX;
        let mut best_ratio = f64::INFINITY;
        for i in 0..m {
            if t[i][enter] > LP_EPS {
                let ratio = t[i][rhs] / t[i][enter];
                if ratio < best_ratio - LP_EPS {
                    best_ratio = ratio;
                    leave = i;
                }
            }
        }
        if leave == usize::MAX {
            return; // unbounded — cannot happen for c >= 0, x >= 0
        }
        lp_pivot(t, basis, leave, enter);
    }
}

/// Minimize `1 * x` subject to `a * x = b`, `x >= 0` (with `b >= 0`).
/// Returns the optimal objective, or `None` if the system is infeasible.
fn lp_min(a: &[Vec<f64>], b: &[f64], n: usize) -> Option<f64> {
    let m = a.len();
    if m == 0 {
        return Some(0.0);
    }
    let total = n + m; // structural variables + one artificial per row
    let mut t = vec![vec![0.0f64; total + 1]; m];
    let mut basis: Vec<usize> = (0..m).map(|i| n + i).collect();
    for i in 0..m {
        t[i][..n].copy_from_slice(&a[i]);
        t[i][n + i] = 1.0;
        t[i][total] = b[i];
    }

    // Phase 1: drive out artificials (minimize their sum).
    let mut cost = vec![0.0f64; total];
    for i in 0..m {
        cost[n + i] = 1.0;
    }
    lp_simplex(&mut t, &mut basis, &cost, total);
    let infeasible: f64 = (0..m).map(|i| cost[basis[i]] * t[i][total]).sum();
    if infeasible > 1e-7 {
        return None;
    }

    // Pivot any leftover (zero-valued) basic artificial back out where possible.
    for i in 0..m {
        if basis[i] >= n {
            if let Some(j) = (0..n).find(|&j| t[i][j].abs() > LP_EPS) {
                lp_pivot(&mut t, &mut basis, i, j);
            }
        }
    }

    // Phase 2: minimize the real objective (1 * x) over structural columns only.
    let mut cost2 = vec![0.0f64; total];
    for c in cost2.iter_mut().take(n) {
        *c = 1.0;
    }
    lp_simplex(&mut t, &mut basis, &cost2, n);
    Some((0..m).filter(|&i| basis[i] < n).map(|i| t[i][total]).sum())
}

/// Admissible heuristic: the LP relaxation of "fewest presses of `ops` to bring
/// `current` to all-zero". Returns `None` when no completion exists (prune).
fn lp_bound(current: &JoltState, ops: &[Operation]) -> Option<usize> {
    let n = ops.len();
    let touched = ops.iter().fold(0usize, |acc, o| acc | o);

    let mut rows: Vec<Vec<f64>> = Vec::new();
    let mut rhs: Vec<f64> = Vec::new();
    for d in 0..JOLT_SLOTS {
        let need = current.get(d);
        if (touched >> d) & 1 == 0 {
            // No remaining button touches counter d.
            if need > 0 {
                return None; // can never be reduced -> dead end
            }
            continue; // 0 = 0, nothing to constrain
        }
        let row = ops.iter().map(|o| ((o >> d) & 1) as f64).collect();
        rows.push(row);
        rhs.push(need as f64);
    }

    let opt = lp_min(&rows, &rhs, n)?;
    // True cost-to-go is an integer >= opt, so round the relaxation up.
    Some((opt - 1e-6).ceil().max(0.0) as usize)
}

fn solve_2(line: &str) -> usize {
    let (_, mut operations, jolts) = parse_line(line);

    operations.sort_by(|a, b| b.count_ones().cmp(&a.count_ones()));

    let mut visited: HashSet<(JoltState, usize)> = HashSet::default();
    let mut heap: BinaryHeap<HeapState> = BinaryHeap::new();

    // (state, steps, buttons pushed)
    // will be subtracting and hitting 0 instead
    heap.push(HeapState {
        steps: 0,
        heuristic: lp_bound(&jolts, &operations).unwrap_or(0),
        jolts,
        buttons: 0,
    });

    while !heap.is_empty() {
        let HeapState {
            jolts: current,
            steps,
            buttons,
            heuristic: _heuristic,
        } = heap.pop().unwrap();

        if current.is_zero() {
            return steps;
        }

        if buttons == operations.len() {
            continue;
        }

        let mut clone_current = current;
        let mut clone_steps = steps;

        'outer: loop {
            if !visited.contains(&(clone_current, buttons + 1)) {
                // Only buttons after this one remain available (fixed order).
                if let Some(h) = lp_bound(&clone_current, &operations[buttons + 1..]) {
                    heap.push(HeapState {
                        jolts: clone_current,
                        steps: clone_steps,
                        heuristic: h,
                        buttons: buttons + 1,
                    });
                }

                // Insert regardless: an infeasible state is infeasible for any
                // path that reaches it, so it never needs to be pushed.
                visited.insert((clone_current, buttons + 1));
            }

            let mut clone_operation = operations[buttons];
            while clone_operation != 0 {
                let d = clone_operation.trailing_zeros() as usize;

                if clone_current.get(d) == 0 {
                    break 'outer;
                }

                clone_current.dec(d);

                clone_operation = &clone_operation & (!(1 << d));
            }

            clone_steps += 1
        }
    }

    unreachable!()
}

impl Day for D10 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        Some(input.lines().map(|l| solve_1(l)).sum::<usize>().to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        Some(
            input
                .par_lines()
                .map(|l| solve_2(l))
                .sum::<usize>()
                .to_string(),
        )
    }
}
