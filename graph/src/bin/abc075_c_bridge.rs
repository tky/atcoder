// https://atcoder.jp/contests/abc075/tasks/abc075_c

// N 頂点 M 辺の無向**連結**グラフ(自己ループ・二重辺なし)。
// 「橋」= その辺を取り除くとグラフが非連結になる辺。橋の本数を求める。
//
// 寝る前の軽い1問(300点)。考えどころ:
// - 制約を最初に見る。N ≤ 50, M ≤ 50 — この小ささは出題者からの何のメッセージ?
// - 「取り除いたら非連結になるか」を、定義どおり1本ずつ試すとしたら、
//   1回の判定に何を使う? それを M 回やると総計算量は?
// - UFでやるなら「非連結」をどう検出する? (今週3回くらいやった、あの数え方)
// - Decayed Bridges(時間逆再生)との違い: あちらは削除の列、こちらは1本ずつ独立。
//   独立なら毎回作り直せばいい — UFに削除機能が要らない理由を一言で
// 制約: 2 ≤ N ≤ 50, N−1 ≤ M ≤ min(N(N−1)/2, 50), 連結保証, a < b
//
// resolve: edges[i] = (a, b)(1-indexed)。返り値 = 橋の本数
fn resolve(n: usize, edges: &[(usize, usize)]) -> usize {
    let edges: Vec<(usize, usize)> = edges.iter().map(|&(a, b)| (a - 1, b - 1)).collect();
    let mut bridge_count = 0;

    for e in 0..edges.len() {
        let mut uf = UnionFind::new(n);
        for (idx, &(a, b)) in edges.iter().enumerate() {
            if idx == e {
                continue;
            }
            uf.unite(a, b);
        }
        if uf.group_count() > 1 {
            bridge_count += 1;
        }
    }

    bridge_count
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
        let edges = [(1, 3), (2, 7), (3, 4), (4, 5), (4, 6), (5, 6), (6, 7)];
        assert_eq!(resolve(7, &edges), 4);
    }

    #[test]
    fn sample_02() {
        // 三角形: どの辺を消しても残り2辺でつながる → 橋なし
        assert_eq!(resolve(3, &[(1, 2), (1, 3), (2, 3)]), 0);
    }

    #[test]
    fn sample_03() {
        // 鎖: 全部橋
        assert_eq!(resolve(6, &[(1, 2), (2, 3), (3, 4), (4, 5), (5, 6)]), 5);
    }

    #[test]
    fn handmade() {
        // 最小: 辺1本 → それが橋
        assert_eq!(resolve(2, &[(1, 2)]), 1);
        // リング50: 橋0 / スター50: 全部橋
        let n = 50;
        let mut ring: Vec<(usize, usize)> = (1..n).map(|i| (i, i + 1)).collect();
        ring.push((1, n));
        assert_eq!(resolve(n, &ring), 0);
        let star: Vec<(usize, usize)> = (2..=n).map(|v| (1, v)).collect();
        assert_eq!(resolve(n, &star), n - 1);
    }

    // ---- naive: 定義そのまま。各辺を除いて BFS し、全頂点に届くか確認 ----
    fn naive(n: usize, edges: &[(usize, usize)]) -> usize {
        let mut bridges = 0;
        for skip in 0..edges.len() {
            let mut adj = vec![Vec::new(); n + 1];
            for (idx, &(a, b)) in edges.iter().enumerate() {
                if idx == skip {
                    continue;
                }
                adj[a].push(b);
                adj[b].push(a);
            }
            let mut seen = vec![false; n + 1];
            seen[1] = true;
            let mut reached = 1;
            let mut q = VecDeque::from([1]);
            while let Some(v) = q.pop_front() {
                for &to in adj[v].iter() {
                    if !seen[to] {
                        seen[to] = true;
                        reached += 1;
                        q.push_back(to);
                    }
                }
            }
            if reached != n {
                bridges += 1;
            }
        }
        bridges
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
            let n = 2 + next(10);
            // 連結保証の再現: 全域木 + 余り辺(自己ループ・二重辺なし)
            let mut es = HashSet::new();
            for v in 2..=n {
                let u = 1 + next((v - 1) as u64);
                es.insert((u.min(v), u.max(v)));
            }
            for _ in 0..next(8) {
                let x = 1 + next(n as u64);
                let y = 1 + next(n as u64);
                if x != y && es.len() < 50 {
                    es.insert((x.min(y), x.max(y)));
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
}
