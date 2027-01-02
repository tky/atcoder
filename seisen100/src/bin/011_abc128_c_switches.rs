// https://atcoder.jp/contests/abc128/tasks/abc128_c
// 精選100問 #11 — 全探索:ビット全探索

// on / off の状態を持つ N 個のスイッチと、M 個の電球がある。
// 電球 i はスイッチ s_i1, s_i2, ..., s_ik に繋がっている(スイッチ番号は 1 始まり)。
// 電球 i は「繋がっているスイッチのうち on のものの個数」を 2 で割った余りが p_i のとき点灯する。
// 全ての電球が点灯するスイッチの on / off の組み合わせは何通りあるか。
// - 1 <= N, M <= 10
// - 1 <= k_i <= N
// - 1 <= s_ij <= N。同じ電球の中で同じスイッチは出てこない
// - p_i は 0 か 1
//
// 例(入力例 1): 電球 2 を点けるにはスイッチ 2 が on。すると電球 1 の on の個数を偶数にするためスイッチ 1 も on。
//   両方 on の 1 通りだけ
fn resolve(n: usize, bulbs: &[Vec<usize>], p: &[usize]) -> usize {
    let bulbs: Vec<usize> = bulbs
        .iter()
        .map(|bulb| {
            let mut bit = 0;
            for &b in bulb {
                bit |= 1 << (b - 1);
            }
            bit
        })
        .collect();

    let mut count = 0;

    for mask in 0..(1 << n) {
        if bulbs
            .iter()
            .enumerate()
            .all(|(idx, &b)| (mask & b).count_ones() % 2 == p[idx] as u32)
        {
            count += 1;
        }
    }

    count
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_01() {
        assert_eq!(resolve(2, &[vec![1, 2], vec![2]], &[0, 1]), 1);
    }

    #[test]
    fn sample_02() {
        assert_eq!(resolve(2, &[vec![1, 2], vec![1], vec![2]], &[0, 0, 1]), 0);
    }

    #[test]
    fn sample_03() {
        assert_eq!(resolve(5, &[vec![1, 2, 5], vec![2, 3]], &[1, 0]), 8);
    }

    // スイッチ 1 個・電球 1 個。on のときだけ点く
    #[test]
    fn single() {
        assert_eq!(resolve(1, &[vec![1]], &[1]), 1);
    }

    #[test]
    fn all_off() {
        assert_eq!(resolve(1, &[vec![1]], &[0]), 1);
    }
}
