// https://atcoder.jp/contests/abc049/tasks/arc065_b

use std::collections::HashMap;

// N 個の都市。K 本の道路と L 本の鉄道(どちらも双方向)。
// 「道路で連結」= 道路だけをたどって行き来できる(自分自身とは常に連結)。
// 鉄道も同様。各都市について、道路と鉄道の**両方**で連結している都市の数を求める。
//
// UF週間 3問目: UF を2本持つ。考えどころ:
// - 「道路で連結」の範囲は、もう言い慣れた言葉で何の単位? 鉄道側にも同じものが
//   もう1つの世界として存在する。都市 v の答えを両方の言葉で言い直すと?
// - 「道路でも鉄道でも v と同じ島」の都市を、v ごとに探しに行くと間に合わない。
//   各都市に (道路の島の代表, 鉄道の島の代表) という**名札のペア**を付けると、
//   答えは何を数えることになる?
// - そのペアの種類は最大いくつありえる? 配列で数えられる範囲か?
//   数えられないなら、代わりの道具は?(計算量の目安も一言: 遅くなるが崖か?)
// - 入力例3には道路にも鉄道にも同じ対 (6,7) が現れる。これは何か特別扱いが要る?
// 制約: 2 ≤ N ≤ 2×10^5, 1 ≤ K, L ≤ 10^5, p < q, r < s,
//       道路同士・鉄道同士に重複なし(道路と鉄道の間では同じ対がありうる)
//
// resolve: roads[i] = (p, q), rails[i] = (r, s)(すべて 1-indexed)。
// 返り値 = 都市 1..N それぞれの「両方で連結している都市の数」
fn resolve(n: usize, roads: &[(usize, usize)], rails: &[(usize, usize)]) -> Vec<usize> {
    let roads: Vec<(usize, usize)> = roads.iter().map(|&(x, y)| (x - 1, y - 1)).collect();
    let rails: Vec<(usize, usize)> = rails.iter().map(|&(x, y)| (x - 1, y - 1)).collect();

    let mut roads_uf = UnionFind::new(n);
    let mut rails_uf = UnionFind::new(n);

    for &(x, y) in roads.iter() {
        roads_uf.unite(x, y);
    }

    for &(x, y) in rails.iter() {
        rails_uf.unite(x, y);
    }

    let mut tag_count = HashMap::new();

    for v in 0..n {
        let key = (roads_uf.find(v), rails_uf.find(v));
        *tag_count.entry(key).or_insert(0) += 1;
    }
    let mut ans = Vec::new();
    for v in 0..n {
        let key = (roads_uf.find(v), rails_uf.find(v));
        ans.push(*tag_count.get(&key).unwrap());
    }
    ans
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
        // 道路では全員連結、鉄道では {2,3} だけ
        let roads = [(1, 2), (2, 3), (3, 4)];
        let rails = [(2, 3)];
        assert_eq!(resolve(4, &roads, &rails), vec![1, 2, 2, 1]);
    }

    #[test]
    fn sample_02() {
        let roads = [(1, 2), (2, 3)];
        let rails = [(1, 4), (2, 3)];
        assert_eq!(resolve(4, &roads, &rails), vec![1, 2, 2, 1]);
    }

    #[test]
    fn sample_03() {
        // 道路と鉄道に同じ対 (6,7) が現れるケース
        let roads = [(1, 2), (2, 3), (2, 5), (6, 7)];
        let rails = [(3, 5), (4, 5), (3, 4), (6, 7)];
        assert_eq!(resolve(7, &roads, &rails), vec![1, 1, 2, 1, 2, 2, 2]);
    }

    #[test]
    fn handmade() {
        // 道路の島 {1,2,3} と鉄道の島 {2,3} の交差
        assert_eq!(resolve(3, &[(1, 2), (2, 3)], &[(2, 3)]), vec![1, 2, 2]);
        // 道路と鉄道が完全に別の場所 → 全員 1(自分だけ)
        assert_eq!(resolve(4, &[(1, 2)], &[(3, 4)]), vec![1, 1, 1, 1]);
    }

    // ---- naive: 定義そのまま。各都市から道路BFSと鉄道BFSで到達集合を作り共通部分を数える ----
    fn naive(n: usize, roads: &[(usize, usize)], rails: &[(usize, usize)]) -> Vec<usize> {
        fn reach_sets(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<bool>> {
            let mut adj = vec![Vec::new(); n + 1];
            for &(a, b) in edges {
                adj[a].push(b);
                adj[b].push(a);
            }
            (1..=n)
                .map(|s| {
                    let mut seen = vec![false; n + 1];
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
                    seen
                })
                .collect()
        }
        let road_reach = reach_sets(n, roads);
        let rail_reach = reach_sets(n, rails);
        (0..n)
            .map(|a| {
                (1..=n)
                    .filter(|&b| road_reach[a][b] && rail_reach[a][b])
                    .count()
            })
            .collect()
    }

    #[test]
    fn random_cross_check() {
        let mut seed = 20261206u64;
        let mut next = |m: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) % m) as usize
        };
        let rand_edges = |n: usize, maxm: u64, next: &mut dyn FnMut(u64) -> usize| {
            let mut es = HashSet::new();
            for _ in 0..(1 + next(maxm)) {
                let x = 1 + next(n as u64);
                let y = 1 + next(n as u64);
                if x != y {
                    es.insert((x.min(y), x.max(y)));
                }
            }
            es.into_iter().collect::<Vec<_>>()
        };
        for _ in 0..300 {
            let n = 2 + next(28);
            let roads = rand_edges(n, 30, &mut next);
            let rails = rand_edges(n, 30, &mut next);
            assert_eq!(
                resolve(n, &roads, &rails),
                naive(n, &roads, &rails),
                "n={n} roads={roads:?} rails={rails:?}"
            );
        }
    }

    #[test]
    fn deep_path() {
        // 道路は全体で1本の鎖、鉄道は {1,2}{3,4}… のペア → 全員の答えは 2
        let n = 200_000;
        let roads: Vec<(usize, usize)> = (1..n).map(|i| (i, i + 1)).collect();
        let rails: Vec<(usize, usize)> = (1..n).step_by(2).map(|i| (i, i + 1)).collect();
        assert_eq!(resolve(n, &roads, &rails), vec![2; n]);
    }

    #[test]
    fn wide_star() {
        // 両方同じスター → 全員 n
        let n = 200_000;
        let star: Vec<(usize, usize)> = (2..=n).map(|v| (1, v)).collect();
        assert_eq!(resolve(n, &star, &star), vec![n; n]);
    }

    #[test]
    fn staggered_pairs() {
        // 道路 {1,2}{3,4}…、鉄道 {2,3}{4,5}… と互い違い → 交差は全員 1。
        // 名札ペアの種類が約 n 個できる(数える入れ物の性能を突くケース)
        let n = 200_000;
        let roads: Vec<(usize, usize)> = (1..n).step_by(2).map(|i| (i, i + 1)).collect();
        let rails: Vec<(usize, usize)> = (2..n).step_by(2).map(|i| (i, i + 1)).collect();
        assert_eq!(resolve(n, &roads, &rails), vec![1; n]);
    }
}
