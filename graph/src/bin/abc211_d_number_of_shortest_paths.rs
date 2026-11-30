// https://atcoder.jp/contests/abc211/tasks/abc211_d

// 無向グラフ(全辺の所要時間1)。都市1から都市Nへ**最短時間で**移動する
// 経路は何通りあるか? 10^9+7 で割った余りを出力。到達不能なら0。
//
// 復習セット3問目: BFS + 数え上げ。ABC309 D で言語化した
// 「キューから出る距離は単調非減少」が、今度は正しさの主役になる。考えどころ:
// - 最短距離だけなら いつものBFS。本数はどう数える?
//   頂点 v への最短経路は、最後の1歩で「どこから」来る? その「どこ」の
//   候補は dist が v よりちょうど1小さい隣人たち。すると
//   ways[v] = それら隣人の ways の合計 — 寄与の足し算(039の主客転倒の親戚)
// - BFS中、to と出会うケースが2つに割れる:
//   ①初発見(dist[to]がまだ番兵) ②発見済みだが dist[to] == dist[v]+1
//   それぞれ ways をどう更新する? ②で push しないのはなぜ?
// - この足し込みが正しいのは「ways[v] が読まれる(=vがpopされて配る側になる)
//   時点で、ways[v] への足し込みが全部終わっている」から。それを保証するのが
//   キューの不変条件 — 距離dの頂点は全員、距離d+1の誰よりも先にpopされる
// - modを忘れると? 経路数は2^50000通りまで膨らむ(diamond_ladderが検出)
// - 都市Nに届かないことがある(入力例3)— 番兵のまま → 0
// 制約: 2 ≤ N ≤ 2×10^5, 0 ≤ M ≤ 2×10^5, A_i < B_i, 重複辺なし, 連結とは限らない
//
// resolve: edges[i] = (a, b) は無向辺(1-indexed)。
// 返り値 = 最短経路の本数 mod 10^9+7(到達不能なら0)
fn resolve(n: usize, edges: &[(usize, usize)]) -> usize {
    let g = build_graph(n, edges);
    let mut dist = vec![usize::MAX; n];
    let mut ways = vec![0; n];
    let mut queue = std::collections::VecDeque::new();

    queue.push_back(0);
    dist[0] = 0;
    ways[0] = 1;

    while let Some(v) = queue.pop_front() {
        for &to in g[v].iter() {
            if dist[to] == usize::MAX {
                queue.push_back(to);
                dist[to] = dist[v] + 1;
            }

            if dist[v] + 1 == dist[to] {
                ways[to] += ways[v];
                ways[to] %= MOD;
            }
        }
    }
    ways[n - 1]
}

const MOD: usize = 1_000_000_007;

type Graph = Vec<Vec<usize>>;

fn build_graph(n: usize, edges: &[(usize, usize)]) -> Graph {
    let mut g: Graph = vec![Vec::new(); n];

    for &(from, to) in edges.iter() {
        g[from - 1].push(to - 1);
        g[to - 1].push(from - 1);
    }

    g
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const MOD: usize = 1_000_000_007;

    #[test]
    fn sample_01() {
        let edges = [(2, 4), (1, 2), (2, 3), (1, 3), (3, 4)];
        assert_eq!(resolve(4, &edges), 2);
    }

    #[test]
    fn sample_02() {
        assert_eq!(resolve(4, &[(1, 3), (2, 3), (2, 4)]), 1);
    }

    #[test]
    fn sample_03() {
        // 辺ゼロ: 到達不能 → 0
        assert_eq!(resolve(2, &[]), 0);
    }

    #[test]
    fn sample_04() {
        let edges = [
            (1, 3),
            (1, 4),
            (2, 3),
            (2, 4),
            (2, 5),
            (2, 6),
            (5, 7),
            (6, 7),
        ];
        assert_eq!(resolve(7, &edges), 4);
    }

    #[test]
    fn handmade() {
        // ひし形: 1→2→4 と 1→3→4 の2通り
        assert_eq!(resolve(4, &[(1, 2), (1, 3), (2, 4), (3, 4)]), 2);
        // つながっていても N に届かない成分
        assert_eq!(resolve(3, &[(1, 2)]), 0);
    }

    // ---- naive: 最短距離Lを求め、長さちょうどLの歩き方をDFSで全列挙(定義そのまま) ----
    fn naive(n: usize, edges: &[(usize, usize)]) -> usize {
        let mut adj = vec![Vec::new(); n + 1];
        for &(a, b) in edges {
            adj[a].push(b);
            adj[b].push(a);
        }
        let mut dist = vec![usize::MAX; n + 1];
        dist[1] = 0;
        let mut q = std::collections::VecDeque::from([1]);
        while let Some(v) = q.pop_front() {
            for &to in adj[v].iter() {
                if dist[to] == usize::MAX {
                    dist[to] = dist[v] + 1;
                    q.push_back(to);
                }
            }
        }
        if dist[n] == usize::MAX {
            return 0;
        }
        let limit = dist[n];
        fn dfs(
            v: usize,
            steps: usize,
            limit: usize,
            n: usize,
            adj: &[Vec<usize>],
            count: &mut usize,
        ) {
            if steps == limit {
                if v == n {
                    *count += 1;
                }
                return;
            }
            for &to in adj[v].iter() {
                dfs(to, steps + 1, limit, n, adj, count);
            }
        }
        let mut count = 0;
        dfs(1, 0, limit, n, &adj, &mut count);
        count % MOD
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
            let n = 2 + next(7); // 2..=8(全列挙が現実的な範囲)
            let mmax = 10.min(n * (n - 1) / 2);
            let m = next((mmax + 1) as u64);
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
        // 鎖 2×10^5: 一本道なので1通り
        let n = 200_000;
        let edges: Vec<(usize, usize)> = (1..n).map(|i| (i, i + 1)).collect();
        assert_eq!(resolve(n, &edges), 1);
    }

    #[test]
    fn diamond_ladder() {
        // ひし形のはしご: ひし形1個ごとに経路が2倍 → 2^50000 通り。
        // modを忘れた実装(オーバーフロー)はここで露見する。
        // 頂点: base_i = 3i+1, 中間2つ = 3i+2, 3i+3。k=50000 → 頂点150001, 辺200000
        let k = 50_000;
        let mut edges = Vec::with_capacity(4 * k);
        for i in 0..k {
            let (base, m1, m2, nb) = (3 * i + 1, 3 * i + 2, 3 * i + 3, 3 * i + 4);
            edges.push((base, m1));
            edges.push((base, m2));
            edges.push((m1, nb));
            edges.push((m2, nb));
        }
        // 2^50000 mod (10^9+7) = 18165451(Python検算値)
        assert_eq!(resolve(3 * k + 1, &edges), 18_165_451);
    }
}
