// https://atcoder.jp/contests/abc214/tasks/abc214_d

use itertools::Itertools;

// N 頂点の木。辺 i は u_i と v_i を結び重み w_i。
// f(i, j) = i から j への(木なので一意の)経路に含まれる辺の重みの最大値。
// 求めるもの: Σ_{i<j} f(i, j)(全ペアの f の総和)。
//
// UF週間 4問目: 一番「UFらしい」計算。考えどころ:
// - ペア側から数えると N²/2 ≈ 5×10^9 ペアで死。視点をひっくり返して(039の主客転倒)、
//   **辺の側**から「この辺はいくつのペアの f に採用されるか × w」を数えたい
// - ある辺 e が f(i,j) に採用される ⇔ i→j の経路の最大が e。
//   「e より重い辺を1本も使わずに i から j へ行ける」状況を作ってから e を見たい。
//   そのためには、辺をどういう**順番**で足していけばいい?
// - その順番で e を足した瞬間、初めてつながるようになったペアたち。
//   彼らの経路の最大重みは何? そしてそのペア数は、合併の瞬間の何×何?
//   (Decayed Bridges で数えた、あの増分)
// - 同じ重みの辺が複数あっても、この論法は壊れない? 処理順で答えが変わらない?
// - 答えの大きさ: N=10^5, w≤10^7 で最大いくら? usize(64bit)に収まる?
//   s1×s2×w の掛け算の途中は?
// 制約: 2 ≤ N ≤ 10^5, 1 ≤ w_i ≤ 10^7, 木であることは保証
//
// resolve: edges[i] = (u, v, w)(u, v は 1-indexed)。返り値 = Σ_{i<j} f(i,j)
fn resolve(n: usize, edges: &[(usize, usize, usize)]) -> usize {
    let edges: Vec<(usize, usize, usize)> = edges
        .iter()
        .map(|&(u, v, w)| (u - 1, v - 1, w))
        .sorted_by_key(|&(_, _, w)| w)
        .collect();

    let mut uf = UnionFind::new(n);
    let mut pair_total = 0;

    for &(u, v, w) in edges.iter() {
        let g = uf.group_size(u) * uf.group_size(v);
        uf.unite(u, v);
        pair_total += g * w;
    }
    pair_total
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

    pub fn group_size(&mut self, x: usize) -> usize {
        let rx = self.find(x);
        self.size[rx]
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
    use std::collections::VecDeque;

    #[test]
    fn sample_01() {
        // f(1,2)=10, f(2,3)=20, f(1,3)=20 → 50
        assert_eq!(resolve(3, &[(1, 2, 10), (2, 3, 20)]), 50);
    }

    #[test]
    fn sample_02() {
        let edges = [(1, 2, 1), (2, 3, 2), (4, 2, 5), (3, 5, 14)];
        assert_eq!(resolve(5, &edges), 76);
    }

    #[test]
    fn handmade() {
        // 最小の木: 辺1本 → f(1,2) = 7
        assert_eq!(resolve(2, &[(1, 2, 7)]), 7);
        // 全部同じ重みのスター: すべてのペアの f = 3 → C(4,2)×3 = 18
        assert_eq!(resolve(4, &[(1, 2, 3), (1, 3, 3), (1, 4, 3)]), 18);
    }

    // ---- naive: 定義そのまま。各頂点から BFS で「経路上の最大重み」を伝播して全ペアを足す ----
    fn naive(n: usize, edges: &[(usize, usize, usize)]) -> usize {
        let mut adj = vec![Vec::new(); n + 1];
        for &(u, v, w) in edges {
            adj[u].push((v, w));
            adj[v].push((u, w));
        }
        let mut total = 0;
        for s in 1..=n {
            let mut max_w = vec![usize::MAX; n + 1]; // 番兵 = 未訪問
            max_w[s] = 0;
            let mut q = VecDeque::from([s]);
            while let Some(x) = q.pop_front() {
                for &(to, w) in adj[x].iter() {
                    if max_w[to] == usize::MAX {
                        max_w[to] = max_w[x].max(w);
                        q.push_back(to);
                    }
                }
            }
            for j in (s + 1)..=n {
                total += max_w[j];
            }
        }
        total
    }

    #[test]
    fn random_cross_check() {
        let mut seed = 20261207u64;
        let mut next = |m: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) % m) as usize
        };
        for _ in 0..300 {
            let n = 2 + next(28);
            // ラベルをシャッフルした木 + 同じ重みが頻発する小さい値域
            let mut labels: Vec<usize> = (1..=n).collect();
            for i in (1..n).rev() {
                let j = next((i + 1) as u64);
                labels.swap(i, j);
            }
            let edges: Vec<(usize, usize, usize)> = (2..=n)
                .map(|v| {
                    let u = 1 + next((v - 1) as u64);
                    (labels[u - 1], labels[v - 1], 1 + next(8))
                })
                .collect();
            assert_eq!(
                resolve(n, &edges),
                naive(n, &edges),
                "n={n} edges={edges:?}"
            );
        }
    }

    #[test]
    fn deep_path() {
        // 鎖 10^5、辺 (i, i+1) の重み i。Σ i·i = 333328333350000(Python検算値)
        let n = 100_000;
        let edges: Vec<(usize, usize, usize)> = (1..n).map(|i| (i, i + 1, i)).collect();
        assert_eq!(resolve(n, &edges), 333_328_333_350_000);
    }

    #[test]
    fn wide_star() {
        // スター 10^5、辺 (1, v) の重み v。Σ v(v−1) = 333333333300000(Python検算値)
        let n = 100_000;
        let edges: Vec<(usize, usize, usize)> = (2..=n).map(|v| (1, v, v)).collect();
        assert_eq!(resolve(n, &edges), 333_333_333_300_000);
    }

    #[test]
    fn descending_weights() {
        // 鎖 10^5 を**重み降順**で与える(入力順に頼った実装はここで落ちる)。
        // 辺 (i, i+1) の重み n−i → 期待値は deep_path と同じ形(Python検算値)
        let n = 100_000;
        let edges: Vec<(usize, usize, usize)> = (1..n).map(|i| (i, i + 1, n - i)).collect();
        assert_eq!(resolve(n, &edges), 333_328_333_350_000);
    }
}
