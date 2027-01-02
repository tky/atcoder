// https://onlinejudge.u-aizu.ac.jp/courses/lesson/1/ALDS1/5/ALDS1_5_A
// 精選100問 #10 — 全探索:ビット全探索

const MAX: usize = 2000;

// 長さ n の数列 A と、q 個の整数 m が与えられる。
// 各 m について、A の要素をいくつか選んで(各要素は 1 回まで)和を m にできるか判定する。
// できれば true(出力は yes)、できなければ false(出力は no)。
// - n <= 20
// - q <= 200
// - 1 <= A_i <= 2000
// - 1 <= m <= 2000
// ※ 制約と入力例は記憶から書いたもの。問題ページで要確認
//
// 例(入力例 1): A = [1, 5, 7, 10, 21] で 17 = 7 + 10 なので yes。2 はどう選んでも作れないので no
fn resolve(a: &[usize], queries: &[usize]) -> Vec<bool> {
    let n = a.len();
    let mut calculatable = vec![false; MAX + 1];

    for mask in 0..(1 << n) {
        let mut tmp = 0;
        for i in 0..n {
            if (mask >> i) & 1 == 1 {
                tmp += a[i];
            }
        }
        if tmp <= MAX {
            calculatable[tmp] = true;
        }
    }

    queries.iter().map(|&q| calculatable[q]).collect()
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_01() {
        assert_eq!(
            resolve(&[1, 5, 7, 10, 21], &[2, 4, 17, 8]),
            vec![false, false, true, true]
        );
    }

    // 全部足した和は作れる。1 つ多いと作れない
    #[test]
    fn use_all() {
        assert_eq!(resolve(&[1, 2, 4], &[7, 8]), vec![true, false]);
    }

    // 同じ要素は 2 回使えない(2 + 2 = 4 は不可)
    #[test]
    fn each_once() {
        assert_eq!(resolve(&[2, 3], &[4, 5]), vec![false, true]);
    }

    #[test]
    fn out_of_range() {
        assert_eq!(resolve(&[1000, 1001], &[2000]), vec![false]);
    }
}
