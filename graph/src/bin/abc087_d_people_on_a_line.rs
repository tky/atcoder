// https://atcoder.jp/contests/abc087/tasks/arc090_b

// x 軸上に N 人。情報 (L, R, D) は「x_R − x_L = D」(R は L の右に距離 D)。
// 嘘が混ざっているかもしれない M 個の情報すべてと矛盾しない座標の組が
// 存在するか判定する。存在すれば Yes、しなければ No。
//
// UF週間ボス戦: 重み付きUF(ポテンシャル)。考えどころ:
// - これまでの UF は「同じ成分か」しか覚えていなかった。今回はさらに
//   「同じ成分の中で差がいくつか」が要る。各頂点に値を1個持たせるとしたら
//   何を持つ? その値の基準(ゼロ点)はどこに置くと都合がいい?
// - find の経路圧縮で頂点の親が根に付け替わる。そのとき持たせた値は
//   どう更新すれば意味が保たれる? 更新の順番(親が先か自分が先か)に注意
// - unite(l, r, d) で2人が別グループのとき: 矛盾は起きえない(なぜ?)。
//   片方の根をもう片方へぶら下げるとき、ぶら下げた根の値をいくつに
//   セットすれば x_r − x_l = d が成り立つ?
// - 同じグループのとき: どの式が成り立たなければ No?
// - 型: 持たせる値は負になりうる? 絶対値の最大は? (N×D で見積もる)
// - 再帰 find の深さ: 経路圧縮だけで木は浅いままと言い切れる?
//   10^5 の鎖テストを両向きで入れてある
// 制約: 1 ≤ N ≤ 10^5, 0 ≤ M ≤ 2×10^5, 0 ≤ D ≤ 10^4,
//       L ≠ R, ペアは両向きとも重複なし, 座標は 0..10^9 の整数
//
// resolve: cons[i] = (l, r, d)(l, r は 1-indexed, x_r − x_l = d)。
// 返り値 = 矛盾しない座標の組が存在するか
fn resolve(n: usize, cons: &[(usize, usize, isize)]) -> bool {
    let cons: Vec<(usize, usize, isize)> =
        cons.iter().map(|&(l, r, d)| (l - 1, r - 1, d)).collect();

    let mut uf = UnionFind::new(n);

    for &(l, r, d) in cons.iter() {
        if uf.same(l, r) {
            if uf.weight(r) - uf.weight(l) != d {
                return false;
            }
        } else {
            uf.unite(l, r, d);
        }
    }
    true
}

pub struct UnionFind {
    parent: Vec<isize>,
    size: Vec<usize>,
    pot: Vec<isize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: vec![-1; n],
            size: vec![1; n],
            pot: vec![0; n],
        }
    }
    pub fn depth(&self, x: usize) -> isize {
        self.pot[x]
    }

    pub fn weight(&self, x: usize) -> isize {
        if self.parent[x] == -1 {
            return 0;
        }
        self.pot[x] + self.weight(self.parent[x] as usize)
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] == -1 {
            return x;
        }
        let root = self.find(self.parent[x] as usize);
        root
    }

    pub fn unite(&mut self, x: usize, y: usize, d: isize) {
        let rx = self.find(x);
        let ry = self.find(y);

        if rx != ry {
            if self.size[rx] < self.size[ry] {
                self.pot[rx] = self.weight(y) - self.weight(x) - d;
                self.parent[rx] = ry as isize;
                self.size[ry] += self.size[rx];
            } else {
                self.pot[ry] = self.weight(x) - self.weight(y) + d;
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
        // (0, 1, 2) などが取れる
        assert!(resolve(3, &[(1, 2, 1), (2, 3, 1), (1, 3, 2)]));
    }

    #[test]
    fn sample_02() {
        // 前2つから x_3 − x_1 = 2 のはずが 5 と矛盾
        assert!(!resolve(3, &[(1, 2, 1), (2, 3, 1), (1, 3, 5)]));
    }

    #[test]
    fn sample_03() {
        assert!(resolve(4, &[(2, 1, 1), (2, 3, 5), (3, 4, 2)]));
    }

    #[test]
    fn sample_04() {
        // 100 を3回足して一周 → 0 のはずが 300
        assert!(!resolve(10, &[(8, 7, 100), (7, 9, 100), (9, 8, 100)]));
    }

    #[test]
    fn sample_05() {
        // 情報ゼロ → どう置いてもいい
        assert!(resolve(100, &[]));
    }

    #[test]
    fn handmade() {
        // D=0(同じ座標)も許される
        assert!(resolve(3, &[(1, 2, 0), (2, 3, 0), (1, 3, 0)]));
        // D=0 の輪に 1 だけ混ぜる → 矛盾
        assert!(!resolve(3, &[(1, 2, 0), (2, 3, 0), (1, 3, 1)]));
        // 独立な2成分はお互いに干渉しない
        assert!(resolve(4, &[(1, 2, 5), (3, 4, 7)]));
    }

    // ---- naive: 定義寄り。制約を辺としたグラフを BFS し各成分に座標を
    // 割り当ててから、全制約 x_r − x_l = d を検査する(別原理) ----
    fn naive(n: usize, cons: &[(usize, usize, isize)]) -> bool {
        let mut adj = vec![Vec::new(); n + 1];
        for &(l, r, d) in cons {
            adj[l].push((r, d)); // x_r = x_l + d
            adj[r].push((l, -d)); // x_l = x_r − d
        }
        let mut x: Vec<Option<isize>> = vec![None; n + 1];
        for s in 1..=n {
            if x[s].is_some() {
                continue;
            }
            x[s] = Some(0);
            let mut q = VecDeque::from([s]);
            while let Some(v) = q.pop_front() {
                let xv = x[v].unwrap();
                for &(to, d) in adj[v].iter() {
                    if x[to].is_none() {
                        x[to] = Some(xv + d);
                        q.push_back(to);
                    }
                }
            }
        }
        cons.iter()
            .all(|&(l, r, d)| x[r].unwrap() - x[l].unwrap() == d)
    }

    #[test]
    fn random_cross_check() {
        let mut seed = 20261210u64;
        let mut next = |m: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) % m) as usize
        };
        for _ in 0..500 {
            let n = 2 + next(8);
            // 真の座標を先に決めて整合する情報を抜き出し、ときどき嘘を混ぜる
            let xs: Vec<isize> = (0..=n).map(|_| next(20) as isize).collect();
            let mut used = HashSet::new();
            let mut cons = Vec::new();
            for _ in 0..next(10) {
                let a = 1 + next(n as u64);
                let b = 1 + next(n as u64);
                if a == b || used.contains(&(a, b)) || used.contains(&(b, a)) {
                    continue;
                }
                used.insert((a, b));
                let (l, r) = if xs[b] >= xs[a] { (a, b) } else { (b, a) };
                let mut d = xs[r] - xs[l];
                if next(4) == 0 {
                    d += 1 + next(3) as isize; // 嘘情報
                }
                cons.push((l, r, d));
            }
            assert_eq!(resolve(n, &cons), naive(n, &cons), "n={n} cons={cons:?}");
        }
    }

    #[test]
    fn long_chain_ascending() {
        // 鎖 10^5、D=10^4。端の値は約 10^9 → 型と木の深さの検査
        let n = 100_000;
        let cons: Vec<(usize, usize, isize)> = (1..n).map(|i| (i, i + 1, 10_000)).collect();
        assert!(resolve(n, &cons));
        let mut bad = cons.clone();
        bad.push((1, n, 1)); // 本当は (n−1)×10^4 のはず
        assert!(!resolve(n, &bad));
    }

    #[test]
    fn long_chain_descending() {
        // 同じ鎖を逆順で与える(ぶら下げ方向が偏る実装はここで深くなる)
        let n = 100_000;
        let cons: Vec<(usize, usize, isize)> = (1..n).rev().map(|i| (i, i + 1, 10_000)).collect();
        assert!(resolve(n, &cons));
    }
}
