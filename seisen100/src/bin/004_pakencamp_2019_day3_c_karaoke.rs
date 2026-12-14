// https://atcoder.jp/contests/pakencamp-2019-day3/tasks/pakencamp_2019_day3_c
// 精選100問 #4 — 全探索:全列挙

// 生徒が N 人、曲が M 曲ある。生徒 i が曲 j を歌うと A[i][j] 点が出る。
// 異なる 2 曲 T1, T2 を選び、生徒全員が両方を歌う。
// 各生徒の得点は「2 曲のうち高い方の点数」。グループの得点は全員の得点の合計。
// 2 曲をうまく選んだときの、グループの得点の最大値を求める。
//
// 例(入力例 2): 曲 1 と曲 3 を選ぶと
//   生徒 1: max(37, 70) = 70, 生徒 2: max(85, 76) = 85, 生徒 3: max(53, 95) = 95
//   合計 250 が最大
//
// 考えどころ:
// - 何を全探索する? 「生徒ごとに一番いい曲」を選ぶのではダメな理由は?
//   (全員が同じ 2 曲を歌う、という条件に注意)
// - 全探索の通り数は? それぞれ合計を出すのに何回? N, M ≤ 100 で間に合う?
// - 答えの最大値はいくつになりうる? その値は u32 に入る?
// 制約: 1 ≤ N ≤ 100, 2 ≤ M ≤ 100, 0 ≤ A[i][j] ≤ 10^8, 入力は全て整数
//
// resolve: a[i][j] = 生徒 i が曲 j を歌ったときの点数(0-indexed)。
// 返り値 = グループの得点の最大値
fn resolve(a: &[Vec<u64>]) -> u64 {
    let m = a[0].len();

    let mut max_score = 0;
    for t1 in 0..m - 1 {
        for t2 in t1 + 1..m {
            max_score = max_score.max(score(a, t1, t2));
        }
    }
    max_score
}

fn score(a: &[Vec<u64>], t1: usize, t2: usize) -> u64 {
    let mut sum = 0;
    for row in a.iter() {
        sum += row[t1].max(row[t2]);
    }
    sum
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    // 期待値は Python の総当たりで検算済み
    #[test]
    fn sample_01() {
        let a = vec![vec![80, 84]];
        assert_eq!(resolve(&a), 84);
    }

    #[test]
    fn sample_02() {
        let a = vec![
            vec![37, 29, 70, 41],
            vec![85, 69, 76, 50],
            vec![53, 10, 95, 100],
        ];
        assert_eq!(resolve(&a), 250);
    }

    #[test]
    fn sample_03() {
        let a = vec![
            vec![31000000, 41000000],
            vec![59000000, 26000000],
            vec![53000000, 58000000],
            vec![97000000, 93000000],
            vec![23000000, 84000000],
            vec![62000000, 64000000],
            vec![33000000, 83000000],
            vec![27000000, 95000000],
        ];
        assert_eq!(resolve(&a), 581000000);
    }

    #[test]
    fn all_zero() {
        let a = vec![vec![0, 0]];
        assert_eq!(resolve(&a), 0);
    }

    #[test]
    fn each_student_has_own_favorite() {
        // 生徒ごとの「一番いい曲」が全員バラバラ。選べるのは 2 曲だけ
        // → 2 人は 5 点、残り 1 人は 1 点で 11
        let a = vec![vec![5, 1, 1], vec![1, 5, 1], vec![1, 1, 5]];
        assert_eq!(resolve(&a), 11);
    }

    #[test]
    fn best_song_is_last() {
        // 最後の曲を組に入れ損なうと落ちる
        let a = vec![vec![1, 2, 3, 100], vec![1, 2, 3, 100]];
        assert_eq!(resolve(&a), 200);
    }

    #[test]
    fn largest() {
        // N = M = 100、全員全曲 10^8 点 → 合計 10^10(u32 の最大値 約 4.3×10^9 を超える)
        let a = vec![vec![100_000_000; 100]; 100];
        assert_eq!(resolve(&a), 10_000_000_000);
    }
}
