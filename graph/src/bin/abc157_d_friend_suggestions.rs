// https://atcoder.jp/contests/abc157/tasks/abc157_d

// SNS に人 1..N。友達関係 M 組、ブロック関係 K 組(どちらも双方向)。
// 人 a にとって人 b が「友達候補」とは、次の4条件を全部満たすこと:
//   ① a ≠ b
//   ② a と b は友達関係でない
//   ③ a と b はブロック関係でない
//   ④ 友達関係だけをたどって a から b に到達できる
// 各人 i = 1..N について友達候補の人数を求める。
//
// UF週間 2問目: size 配列が初めて「答えの計算」に直接登場する。考えどころ:
// - 条件④の「到達できる範囲」は、昨日の言葉で言うと何の単位?
//   その人数を出発点に、①②③を引き算に翻訳すると?
// - size を読んでいいのはいつ? (union の途中、負けた根の size はどうなっていた?)
// - ブロック関係は unite する? しない? 引くのはどんなときだけ?
//   (違う島のブロックペアは、そもそも④の時点で…?)
// - 答えは負にならないか? ②で引く相手と③で引く相手は、どちらも
//   ④の人数に数えられているか? 二重に引いてしまうことはないか?
//   (制約の「友達とブロックは同じ組にならない」保証がどこで効くか)
// 制約: 2 ≤ N ≤ 10^5, 0 ≤ M ≤ 10^5, 0 ≤ K ≤ 10^5, 自己ループなし,
//       友達ペア同士・ブロックペア同士・友達とブロックの間に(無向の)重複なし
//
// resolve: friendships[i] = (a, b), blockships[i] = (c, d)(すべて 1-indexed)。
// 返り値 = 人 1..N それぞれの友達候補の人数
fn resolve(n: usize, friendships: &[(usize, usize)], blockships: &[(usize, usize)]) -> Vec<usize> {
    let friendships: Vec<(usize, usize)> =
        friendships.iter().map(|&(x, y)| (x - 1, y - 1)).collect();
    let blockships: Vec<(usize, usize)> = blockships.iter().map(|&(x, y)| (x - 1, y - 1)).collect();

    let mut uf = UnionFind::new(n);
    let friend_graph = build_graph(n, &friendships);
    let block_graph = build_graph(n, &blockships);

    for &(x, y) in friendships.iter() {
        uf.unite(x, y);
    }

    let mut candidates = Vec::new();

    for x in 0..n {
        let group_count = uf.group_count(x);
        // 自分自身を友人にカウントする
        let friend_count = friend_graph[x].len() + 1;
        let block_count = block_graph[x].iter().filter(|&v| uf.same(x, *v)).count();
        candidates.push(group_count - friend_count - block_count);
    }

    candidates
}

type Graph = Vec<Vec<usize>>;

fn build_graph(n: usize, edges: &[(usize, usize)]) -> Graph {
    let mut g: Graph = vec![Vec::new(); n];
    for &(from, to) in edges.iter() {
        g[from].push(to);
        g[to].push(from);
    }
    g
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

    pub fn group_count(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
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
        let friendships = [(2, 1), (1, 3), (3, 2), (3, 4)];
        let blockships = [(4, 1)];
        assert_eq!(resolve(4, &friendships, &blockships), vec![0, 1, 0, 1]);
    }

    #[test]
    fn sample_02() {
        // 5人全員が互いに友達(完全グラフ) → 候補なし
        let friendships = [
            (1, 2),
            (1, 3),
            (1, 4),
            (1, 5),
            (3, 2),
            (2, 4),
            (2, 5),
            (4, 3),
            (5, 3),
            (4, 5),
        ];
        assert_eq!(resolve(5, &friendships, &[]), vec![0, 0, 0, 0, 0]);
    }

    #[test]
    fn sample_03() {
        let friendships = [
            (10, 1),
            (6, 7),
            (8, 2),
            (2, 5),
            (8, 4),
            (7, 3),
            (10, 9),
            (6, 4),
            (5, 8),
        ];
        let blockships = [(2, 6), (7, 5), (3, 1)];
        assert_eq!(
            resolve(10, &friendships, &blockships),
            vec![1, 3, 5, 4, 3, 3, 3, 3, 1, 0]
        );
    }

    #[test]
    fn handmade() {
        // 友達ゼロ: 誰にも到達できないので、ブロックがあっても全員 0
        assert_eq!(resolve(5, &[], &[(1, 2)]), vec![0, 0, 0, 0, 0]);
        // island {1,2,3} と {4,5}。ブロック (3,4) は島をまたぐので引かれない
        let friendships = [(1, 2), (2, 3), (4, 5)];
        let blockships = [(3, 4), (1, 3)];
        // 1: {2,3}到達, 友達2を除き, ブロック3を除き → 0
        // 3: {1,2}到達, 友達2を除き, ブロック1を除き → 0
        // 4,5: 互いに友達のみ → 0。2: 友達1,3のみ → 0
        assert_eq!(resolve(5, &friendships, &blockships), vec![0, 0, 0, 0, 0]);
        // 鎖 1-2-3-4: 端の1は {3,4} が候補
        assert_eq!(resolve(4, &[(1, 2), (2, 3), (3, 4)], &[]), vec![2, 1, 1, 2]);
    }

    // ---- naive: 定義そのまま。各 a から BFS して到達集合を作り、4条件を全部検査 ----
    fn naive(
        n: usize,
        friendships: &[(usize, usize)],
        blockships: &[(usize, usize)],
    ) -> Vec<usize> {
        let mut adj = vec![Vec::new(); n + 1];
        let mut friend_pairs = HashSet::new();
        for &(a, b) in friendships {
            adj[a].push(b);
            adj[b].push(a);
            friend_pairs.insert((a.min(b), a.max(b)));
        }
        let block_pairs: HashSet<(usize, usize)> = blockships
            .iter()
            .map(|&(c, d)| (c.min(d), c.max(d)))
            .collect();
        let mut result = Vec::with_capacity(n);
        for a in 1..=n {
            let mut seen = vec![false; n + 1];
            seen[a] = true;
            let mut q = VecDeque::from([a]);
            while let Some(v) = q.pop_front() {
                for &to in adj[v].iter() {
                    if !seen[to] {
                        seen[to] = true;
                        q.push_back(to);
                    }
                }
            }
            let mut count = 0;
            for b in 1..=n {
                let key = (a.min(b), a.max(b));
                if b != a && seen[b] && !friend_pairs.contains(&key) && !block_pairs.contains(&key)
                {
                    count += 1;
                }
            }
            result.push(count);
        }
        result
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
        for _ in 0..300 {
            let n = 2 + next(28);
            // 制約通り: 友達ペアとブロックペアは(無向として)全体で重複なし
            let mut used = HashSet::new();
            let mut friendships = Vec::new();
            let mut blockships = Vec::new();
            for _ in 0..next(40) {
                let x = 1 + next(n as u64);
                let y = 1 + next(n as u64);
                if x != y && used.insert((x.min(y), x.max(y))) {
                    friendships.push((x, y));
                }
            }
            for _ in 0..next(15) {
                let x = 1 + next(n as u64);
                let y = 1 + next(n as u64);
                if x != y && used.insert((x.min(y), x.max(y))) {
                    blockships.push((x, y));
                }
            }
            assert_eq!(
                resolve(n, &friendships, &blockships),
                naive(n, &friendships, &blockships),
                "n={n} friendships={friendships:?} blockships={blockships:?}"
            );
        }
    }

    #[test]
    fn deep_path() {
        // 鎖 10^5 + 両端をブロック: 全員の答えが n-3 に揃う
        // (中間: n-1 から友達2人 / 端: n-1 から友達1人とブロック1人)
        let n = 100_000;
        let friendships: Vec<(usize, usize)> = (1..n).map(|i| (i, i + 1)).collect();
        let blockships = [(1, n)];
        assert_eq!(resolve(n, &friendships, &blockships), vec![n - 3; n]);
    }

    #[test]
    fn wide_star() {
        // スター 10^5 + 葉同士のブロック (2,3):
        // 中心1は全員と友達 → 0。葉2,3は n-3。他の葉は n-2
        let n = 100_000;
        let friendships: Vec<(usize, usize)> = (2..=n).map(|v| (1, v)).collect();
        let blockships = [(2, 3)];
        let mut expected = vec![n - 2; n];
        expected[0] = 0;
        expected[1] = n - 3;
        expected[2] = n - 3;
        assert_eq!(resolve(n, &friendships, &blockships), expected);
    }
}
