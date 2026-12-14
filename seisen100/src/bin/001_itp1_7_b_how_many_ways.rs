// https://onlinejudge.u-aizu.ac.jp/courses/lesson/2/ITP1/7/ITP1_7_B
// 精選100問 #1 — 全探索:全列挙

// 1 から n までの数の中から、重複なしで 3 つ選ぶ。
// 合計が x になる組み合わせの数を求める。
// ({1, 3, 5} と {3, 1, 5} は同じ組み合わせ。)
//
// 考えどころ:
// - 「重複なし」と「順番違いは同じ」を、ループの範囲だけで同時に表すには?
//   (選んだ 3 つを小さい順に a, b, c と名付けると、a, b, c の範囲はどう書ける?)
// - 計算量は? n ≤ 100 で 3 重ループは何回まわる? 間に合う?
// 制約: 3 ≤ n ≤ 100, 0 ≤ x ≤ 300
//
// 入力は「n x」の行が続き、「0 0」で終わる(データセットが複数)。
// まずは resolve を1データセット分だけ書く。main(標準入力)は後回し。
//
// resolve: 返り値 = 合計が x になる 3 つ組の数
fn resolve(n: usize, x: usize) -> usize {
    let mut count = 0;
    for n1 in 1..=n - 2 {
        for n2 in n1 + 1..=n - 1 {
            for n3 in n2 + 1..=n {
                if n1 + n2 + n3 == x {
                    count += 1;
                }
            }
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

    // 期待値は Python の itertools.combinations で総当たりして検算済み
    #[test]
    fn sample_01() {
        // {1, 3, 5}, {2, 3, 4}
        assert_eq!(resolve(5, 9), 2);
    }

    #[test]
    fn smallest_n() {
        assert_eq!(resolve(3, 6), 1); // {1, 2, 3} だけ
        assert_eq!(resolve(3, 5), 0);
    }

    #[test]
    fn x_zero() {
        assert_eq!(resolve(4, 0), 0);
    }

    #[test]
    fn largest_n() {
        assert_eq!(resolve(100, 150), 1225);
        assert_eq!(resolve(100, 297), 1); // {98, 99, 100} だけ
        assert_eq!(resolve(100, 298), 0); // 最大の 3 つ組でも 297
    }
}
