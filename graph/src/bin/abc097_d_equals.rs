// https://atcoder.jp/contests/abc097/tasks/arc097_b

// 順列 p_1..p_N と M 個のペア (x_j, y_j)。
// 「j を選んで p_{x_j} と p_{y_j} を交換」を何回でも(同じ j の再利用も可)。
// p_i = i となる i の個数の最大値を求める。
//
// 疲れ気味の日の軽い1問(400点)。考えどころ:
// - ペア (x, y) は「位置 x と位置 y の中身を交換できる」。これを辺と見ると
//   何のグラフができる? 同じ連結成分の中で、値はどこまで動かせる?
// - 「p_i = i にできる」= いま位置 i にいる値 p_i を位置 p_i へ送り込める。
//   それができる条件を UF の言葉で一言にすると?
// - 複数の i を同時に直せる保証は? 1個直すと別の i が壊れたりしない?
//   (入力例2: j=1, j=2, j=1 の3手で 3 2 1 → 1 2 3 全部直る)
// - 計算量は? N, M ≤ 10^5 でどこまで許される?
// 制約: 2 ≤ N ≤ 10^5, 1 ≤ M ≤ 10^5, p は 1..N の順列, x_j ≠ y_j, ペアに重複なし
//
// resolve: p[i] = p_{i+1}(1-indexed の値), pairs[j] = (x, y)(1-indexed)。
// 返り値 = p_i = i にできる i の最大個数
fn resolve(n: usize, p: &[usize], pairs: &[(usize, usize)]) -> usize {
    let pairs: Vec<(usize, usize)> = pairs.iter().map(|&(i, j)| (i - 1, j - 1)).collect();
    let p: Vec<usize> = p.iter().map(|&x| x - 1).collect();

    let mut uf = UnionFind::new(n);
    for &(i, j) in pairs.iter() {
        uf.unite(i, j);
    }

    let mut pos = vec![usize::MAX; n];
    for (i, &x) in p.iter().enumerate() {
        pos[x] = i;
    }

    let mut count = 0;

    for &i in p.iter() {
        if uf.same(i, pos[i]) {
            count += 1;
        }
    }

    count
}

pub struct UnionFind {
    parent: Vec<isize>,
    size: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: vec![-1; n],
            size: vec![1; n],
        }
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] == -1 {
            return x;
        }
        let root = self.find(self.parent[x] as usize);
        self.parent[x] = root as isize;
        root
    }

    pub fn unite(&mut self, x: usize, y: usize) {
        let rx = self.find(x);
        let ry = self.find(y);

        if rx != ry {
            if self.size[rx] < self.size[ry] {
                self.parent[rx] = ry as isize;
                self.size[ry] += self.size[rx];
            } else {
                self.parent[ry] = rx as isize;
                self.size[rx] += self.size[ry];
            }
        }
    }

    pub fn same(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn sample_01() {
        // j=1 で p = 1 3 5 4 2 → 固定点 2 個が最大
        assert_eq!(resolve(5, &[5, 3, 1, 4, 2], &[(1, 3), (5, 4)]), 2);
    }

    #[test]
    fn sample_02() {
        // j=1, j=2, j=1 の3手で 3 2 1 → 1 2 3
        assert_eq!(resolve(3, &[3, 2, 1], &[(1, 2), (2, 3)]), 3);
    }

    #[test]
    fn sample_03() {
        let p = [5, 3, 6, 8, 7, 10, 9, 1, 2, 4];
        let pairs = [
            (3, 1),
            (4, 1),
            (5, 9),
            (2, 5),
            (6, 5),
            (3, 5),
            (8, 9),
            (7, 9),
        ];
        assert_eq!(resolve(10, &p, &pairs), 8);
    }

    #[test]
    fn sample_04() {
        // 最初から全部そろっている → 何もしない
        assert_eq!(resolve(5, &[1, 2, 3, 4, 5], &[(1, 5)]), 5);
    }

    #[test]
    fn handmade() {
        // 逆順 2 要素 + そのペア → 直せる
        assert_eq!(resolve(2, &[2, 1], &[(1, 2)]), 2);
        // 逆順 2 要素だがペアが届かない → 0
        assert_eq!(resolve(3, &[2, 1, 3], &[(2, 3)]), 1);
    }

    // ---- naive: 定義そのまま。到達できる順列を BFS で全列挙し固定点数の最大 ----
    fn naive(_n: usize, p: &[usize], pairs: &[(usize, usize)]) -> usize {
        let start: Vec<usize> = p.to_vec();
        let mut seen = HashSet::from([start.clone()]);
        let mut q = VecDeque::from([start]);
        let mut best = 0;
        while let Some(cur) = q.pop_front() {
            let fixed = cur.iter().enumerate().filter(|&(i, &v)| v == i + 1).count();
            best = best.max(fixed);
            for &(x, y) in pairs {
                let mut nxt = cur.clone();
                nxt.swap(x - 1, y - 1);
                if !seen.contains(&nxt) {
                    seen.insert(nxt.clone());
                    q.push_back(nxt);
                }
            }
        }
        best
    }

    #[test]
    fn random_cross_check() {
        let mut seed = 20261208u64;
        let mut next = |m: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) % m) as usize
        };
        for _ in 0..300 {
            let n = 2 + next(6); // n ≤ 7: 順列全列挙が爆発しない範囲
            let mut p: Vec<usize> = (1..=n).collect();
            for i in (1..n).rev() {
                let j = next((i + 1) as u64);
                p.swap(i, j);
            }
            let mut es = HashSet::new();
            for _ in 0..next(6) {
                let x = 1 + next(n as u64);
                let y = 1 + next(n as u64);
                if x != y {
                    es.insert((x.min(y), x.max(y)));
                }
            }
            let pairs: Vec<(usize, usize)> = es.into_iter().collect();
            assert_eq!(
                resolve(n, &p, &pairs),
                naive(n, &p, &pairs),
                "n={n} p={p:?} pairs={pairs:?}"
            );
        }
    }

    #[test]
    fn large_chain() {
        // 性能: n = 10^5 の逆順列 + 隣接ペア全部 → 全部直せる
        let n = 100_000;
        let p: Vec<usize> = (1..=n).rev().collect();
        let pairs: Vec<(usize, usize)> = (1..n).map(|i| (i, i + 1)).collect();
        assert_eq!(resolve(n, &p, &pairs), n);
    }
}
