// https://atcoder.jp/contests/abc126/tasks/abc126_e

// N枚のカードが伏せてあり、各カードの中身 A_i は 1 か 2。
// 条件 i: A_{X_i} + A_{Y_i} + Z_i は偶数(X, Y, Z は既知、矛盾なし保証)。
// 魔法1回(コスト1)で好きなカード1枚の中身を見られる。
// 全カードの中身を**確実に**当てるための最小コストは?
//
// UF週間 1問目(軽め): モデル化が本体。考えどころ:
// - 条件の正体: Z_i は既知の数。「A_X + A_Y + Z が偶数」という式から、
//   A_X を知った瞬間、A_Y について何が言える?(偶奇の算数)
// - つまり条件は「知識が伝わる管」。管をグラフの辺と見ると、
//   魔法1回で中身が分かる範囲はどこまで?
// - 答えはその言い換えから一撃。ただし「それで足りる」(上界)と
//   「それより安くできない」(下界)の両方を一言ずつ言えること。
//   下界のヒント: ある島のカードを全部見ても、別の島について何が分かる?
// - UFで「成分の個数」を数える方法は2通り: 最後に根を数える /
//   合併が成功するたびにカウンタを減らす。好きな方で
// - Z の値そのものは答えに影響するか?
// 制約: 2 ≤ N ≤ 10^5, 1 ≤ M ≤ 10^5, 1 ≤ X_i < Y_i ≤ N, 1 ≤ Z_i ≤ 100,
//       (X_i, Y_i) は相異なる, 矛盾なし
//
// resolve: conditions[i] = (x, y, z)(x, y は 1-indexed)。返り値 = 最小コスト
fn resolve(n: usize, conditions: &[(usize, usize, usize)]) -> usize {
    let mut uf = UnionFind::new(n);
    let conditions: Vec<(usize, usize)> =
        conditions.iter().map(|&(x, y, _)| (x - 1, y - 1)).collect();
    for &(x, y) in conditions.iter() {
        uf.union(x, y);
    }
    uf.group_count()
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

    pub fn group_count(&self) -> usize {
        self.parent.iter().filter(|&x| *x == -1).count()
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] == -1 {
            return x;
        }

        let root = self.find(self.parent[x] as usize);
        self.parent[x] = root as isize;
        root
    }

    pub fn union(&mut self, x: usize, y: usize) {
        let rx = self.find(x);
        let ry = self.find(y);
        if rx != ry {
            // 要素が大きい方が勝って、要素が小さい方を吸収する
            if self.size[rx] < self.size[ry] {
                // つまり、要素が小さい方の代表元の親を書き換える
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
        // {1,2} と {3} — 2回
        assert_eq!(resolve(3, &[(1, 2, 1)]), 2);
    }

    #[test]
    fn sample_02() {
        let conds = [(1, 2, 1), (2, 3, 2), (1, 3, 3), (4, 5, 4), (5, 6, 5)];
        assert_eq!(resolve(6, &conds), 2);
    }

    #[test]
    fn sample_03() {
        // n=10^5 で条件1本: {1, 100000} と孤立 99998 枚 → 99999
        assert_eq!(resolve(100_000, &[(1, 100_000, 100)]), 99_999);
    }

    #[test]
    fn handmade() {
        // 2枚が1本の管でつながる → 1回
        assert_eq!(resolve(2, &[(1, 2, 2)]), 1);
        // 同じペアに実質重複する条件(X<Yは相異なるが連結的に冗長)があっても壊れない
        assert_eq!(resolve(3, &[(1, 2, 2), (2, 3, 2), (1, 3, 2)]), 1);
    }

    // ---- naive: BFSで連結成分を数える(UFとは別原理の答え合わせ) ----
    fn naive(n: usize, conditions: &[(usize, usize, usize)]) -> usize {
        let mut adj = vec![Vec::new(); n + 1];
        for &(x, y, _) in conditions {
            adj[x].push(y);
            adj[y].push(x);
        }
        let mut seen = vec![false; n + 1];
        let mut components = 0;
        for s in 1..=n {
            if seen[s] {
                continue;
            }
            components += 1;
            seen[s] = true;
            let mut q = VecDeque::from([s]);
            while let Some(v) = q.pop_front() {
                for &to in adj[v].iter() {
                    if !seen[to] {
                        seen[to] = true;
                        q.push_back(to);
                    }
                }
            }
        }
        components
    }

    #[test]
    fn random_cross_check() {
        let mut seed = 20261130u64;
        let mut next = |m: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) % m) as usize
        };
        for _ in 0..300 {
            let n = 2 + next(30);
            // 真の割り当てを決めてから Z の偶奇を合わせる(矛盾なし保証の再現)
            let truth: Vec<usize> = (0..n).map(|_| 1 + next(2)).collect();
            let m = 1 + next(40);
            let mut es = HashSet::new();
            let mut tries = 0;
            while es.len() < m && tries < 200 {
                tries += 1;
                let x = 1 + next(n as u64);
                let y = 1 + next(n as u64);
                if x != y {
                    es.insert((x.min(y), x.max(y)));
                }
            }
            let conditions: Vec<(usize, usize, usize)> = es
                .into_iter()
                .map(|(x, y)| {
                    let parity = (truth[x - 1] + truth[y - 1]) % 2;
                    let mut z = 1 + 2 * next(50);
                    if (parity + z) % 2 != 0 {
                        z += 1;
                    }
                    (x, y, z)
                })
                .collect();
            assert_eq!(
                resolve(n, &conditions),
                naive(n, &conditions),
                "n={n} conditions={conditions:?}"
            );
        }
    }

    #[test]
    fn deep_path() {
        // 鎖 10^5: 全部1つの島 → 1
        let n = 100_000;
        let conds: Vec<(usize, usize, usize)> = (1..n).map(|i| (i, i + 1, 2)).collect();
        assert_eq!(resolve(n, &conds), 1);
    }

    #[test]
    fn wide_star() {
        // スター 10^5: これも1つの島 → 1
        let n = 100_000;
        let conds: Vec<(usize, usize, usize)> = (2..=n).map(|v| (1, v, 2)).collect();
        assert_eq!(resolve(n, &conds), 1);
    }
}
