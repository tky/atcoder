// https://atcoder.jp/contests/abc231/tasks/abc231_d

// 1..N の N 人を横一列に並べたい。条件 i: 「人 A_i と人 B_i は隣り合っている」。
// M 個の条件を全部満たす並べ方は存在するか? (Yes/No)
//
// 復習セット2問目(軽め): モデル化 + Union-Find の復習。考えどころ:
// - 「隣り合え」という条件をグラフの辺と見ると、「全条件を満たす横一列」が
//   存在するのはグラフがどんな形のときか? 一列に並んだ人たちの隣接関係が
//   作る形を想像すると、ありえない形が2種類見えてくる:
//   ① 1人が3人以上と隣り合うことはできる?(入力例2がこれ)
//   ② ①をすり抜ける反例がもう1種類ある — handmade の三角形。
//     3人とも相手は2人ずつなのに、なぜ並べられない?
// - ②の検出は Union-Find の仕事(ABC120 D で使った「同じ成分かチェックして
//   からつなぐ」そのもの)。辺を1本ずつ処理して、失格条件に当たった瞬間 No
// - 次数の管理は配列1本。つまり UF + deg で O(M α)
// 制約: 2 ≤ N ≤ 10^5, 0 ≤ M ≤ 10^5, 1 ≤ A_i < B_i ≤ N, (A_i,B_i)は相異なる
//
// resolve: edges[i] = (a, b) は条件(1-indexed, a < b)。返り値 = "Yes" / "No"
fn resolve(n: usize, edges: &[(usize, usize)]) -> String {
    let edges: Vec<(usize, usize)> = edges.iter().map(|&(x, y)| (x - 1, y - 1)).collect();

    let mut dec = vec![0; n];
    let mut uf = UnionFind::new(n);

    for &(x, y) in edges.iter() {
        dec[x] += 1;
        dec[y] += 1;

        if dec[x] > 2 || dec[y] > 2 {
            return "No".to_string();
        }
        if uf.same(x, y) {
            return "No".to_string();
        }
        uf.union(x, y);
    }

    "Yes".to_string()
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

    pub fn union(&mut self, x: usize, y: usize) {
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

    #[test]
    fn sample_01() {
        // 4,1,3,2 と並べれば OK
        assert_eq!(resolve(4, &[(1, 3), (2, 3)]), "Yes");
    }

    #[test]
    fn sample_02() {
        // 4 が 3 人と隣り合うのは不可能
        assert_eq!(resolve(4, &[(1, 4), (2, 4), (3, 4)]), "No");
    }

    #[test]
    fn handmade() {
        // 三角形: 次数は全員2なのに並べられない(次数チェックだけの実装を落とす)
        assert_eq!(resolve(3, &[(1, 2), (2, 3), (1, 3)]), "No");
        // 完全な鎖: ギリギリ Yes
        assert_eq!(resolve(5, &[(1, 2), (2, 3), (3, 4), (4, 5)]), "Yes");
        // 条件なし: 好きに並べてよい
        assert_eq!(resolve(3, &[]), "Yes");
    }

    // ---- naive: 全順列を試して全条件(位置が隣)を満たす並びを探す(定義そのまま) ----
    fn naive(n: usize, edges: &[(usize, usize)]) -> String {
        fn permute(
            rest: &mut Vec<usize>,
            acc: &mut Vec<usize>,
            edges: &[(usize, usize)],
            found: &mut bool,
        ) {
            if *found {
                return;
            }
            if rest.is_empty() {
                let mut pos = vec![0usize; acc.len() + 1];
                for (i, &v) in acc.iter().enumerate() {
                    pos[v] = i;
                }
                if edges.iter().all(|&(a, b)| pos[a].abs_diff(pos[b]) == 1) {
                    *found = true;
                }
                return;
            }
            for i in 0..rest.len() {
                let v = rest.remove(i);
                acc.push(v);
                permute(rest, acc, edges, found);
                acc.pop();
                rest.insert(i, v);
            }
        }
        let mut rest: Vec<usize> = (1..=n).collect();
        let mut found = false;
        permute(&mut rest, &mut Vec::new(), edges, &mut found);
        if found {
            "Yes".to_string()
        } else {
            "No".to_string()
        }
    }

    #[test]
    fn random_cross_check() {
        use std::collections::HashSet;
        let mut seed = 20261126u64;
        let mut next = |m: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) % m) as usize
        };
        for _ in 0..300 {
            let n = 2 + next(6); // 2..=7(順列が回る範囲)
            let m = next((8.min(n * (n - 1) / 2) + 1) as u64);
            let mut es = HashSet::new();
            let mut tries = 0;
            while es.len() < m && tries < 100 {
                tries += 1;
                let a = 1 + next(n as u64);
                let b = 1 + next(n as u64);
                if a != b {
                    es.insert((a.min(b), a.max(b)));
                }
            }
            let edges: Vec<(usize, usize)> = es.into_iter().collect();
            assert_eq!(
                resolve(n, &edges),
                naive(n, &edges),
                "n={n} edges={edges:?}"
            );
        }
    }

    #[test]
    fn deep_path() {
        // 完全な鎖 10^5: 全部つながって Yes
        let n = 100_000;
        let edges: Vec<(usize, usize)> = (1..n).map(|i| (i, i + 1)).collect();
        assert_eq!(resolve(n, &edges), "Yes");
    }

    #[test]
    fn wide_star() {
        // スター 10^5: 中心の次数がアウトで No(早期終了できるか)
        let n = 100_000;
        let edges: Vec<(usize, usize)> = (2..=n).map(|v| (1, v)).collect();
        assert_eq!(resolve(n, &edges), "No");
    }

    #[test]
    fn big_ring() {
        // 一周の輪 10^5: 次数は全員2 — それでも No と言えるか
        let n = 100_000;
        let mut edges: Vec<(usize, usize)> = (1..n).map(|i| (i, i + 1)).collect();
        edges.push((1, n));
        assert_eq!(resolve(n, &edges), "No");
    }
}
