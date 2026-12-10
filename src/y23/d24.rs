use crate::util::Day;
use faer::linalg::solvers::Solve;
use faer::Mat;

pub struct D24;
crate::register!(D24);

type Vec3 = [i64; 3];

fn parse(input: &str) -> Vec<(Vec3, Vec3)> {
    input
        .lines()
        .map(|line| {
            let n: Vec<i64> = line
                .split([',', '@'])
                .map(|s| s.trim().parse().unwrap())
                .collect();
            ([n[0], n[1], n[2]], [n[3], n[4], n[5]])
        })
        .collect()
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

impl Day for D24 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let stones = parse(input);
        let (lo, hi) = (200000000000000.0, 400000000000000.0);
        let mut total = 0;
        for (i, &(pi, vi)) in stones.iter().enumerate() {
            for &(pj, vj) in &stones[i + 1..] {
                // no perps
                let det = (vj[0] * vi[1] - vi[0] * vj[1]) as f64;
                if det == 0.0 {
                    continue;
                }

                // otherwise calculate interseection
                let (dx, dy) = ((pj[0] - pi[0]) as f64, (pj[1] - pi[1]) as f64);
                let t = (vj[0] as f64 * dy - vj[1] as f64 * dx) / det;
                let s = (vi[0] as f64 * dy - vi[1] as f64 * dx) / det;
                let x = pi[0] as f64 + t * vi[0] as f64;
                let y = pi[1] as f64 + t * vi[1] as f64;
                if t >= 0.0 && s >= 0.0 && (lo..=hi).contains(&x) && (lo..=hi).contains(&y) {
                    total += 1;
                }
            }
        }
        Some(total.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let stones = parse(input);
        // (p - pi) x (v - vi) = 0 for each stone
        // we need 3 stones to determine the linear equation
        let (p0, v0) = stones[0];
        let mut a = Mat::<f64>::zeros(6, 6);
        let mut b = Mat::<f64>::zeros(6, 1);
        for j in 1..=2 {
            let (pj, vj) = stones[j];
            let d: Vec3 = std::array::from_fn(|k| pj[k] - p0[k]);
            let w: Vec3 = std::array::from_fn(|k| vj[k] - v0[k]);
            let rows = [
                [0, w[2], -w[1], 0, -d[2], d[1]],
                [-w[2], 0, w[0], d[2], 0, -d[0]],
                [w[1], -w[0], 0, -d[1], d[0], 0],
            ];
            let rhs = cross(d, vj);
            for k in 0..3 {
                let r = 3 * (j - 1) + k;
                for c in 0..6 {
                    a[(r, c)] = rows[k][c] as f64;
                }
                b[(r, 0)] = rhs[k] as f64;
            }
        }
        let x = a.partial_piv_lu().solve(&b);
        let total: i64 = (0..3).map(|k| x[(k, 0)].round() as i64 + p0[k]).sum();
        Some(total.to_string())
    }
}
