// https://atcoder.jp/contests/abc106/tasks/abc106_b
// 精選100問 #2 — 全探索:全列挙

// 105 という数は、とても特徴的な性質をもつ。
// 「奇数」であり、「正の約数をちょうど 8 個もつ」。
// 1 以上 N 以下の数のうち、この 2 つの性質を両方もつものはいくつあるか。
//
// (105 の約数: 1, 3, 5, 7, 15, 21, 35, 105 の 8 個)
//
// 考えどころ:
// - 「k の約数の個数」はどうやって数える? k を何で割ってみればいい?
// - 全部の k について約数を数えると、合計で何回割り算する? N ≤ 200 で間に合う?
// 制約: 1 ≤ N ≤ 200, N は整数
//
// resolve: 返り値 = 1..=N のうち「奇数かつ約数ちょうど 8 個」の数の個数
fn resolve(n: usize) -> usize {
    let mut count = 0;
    for k in 1..=n {
        if k % 2 == 0 {
            continue;
        }
        if count_divisors(k) == 8 {
            count += 1;
        }
    }
    count
}

fn count_divisors(k: usize) -> usize {
    let mut count = 0;
    for d in 1..=k {
        if k % d == 0 {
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

    // 期待値は Python の総当たりで検算済み
    // (200 以下の該当: 105, 135, 165, 189, 195)
    #[test]
    fn sample_01() {
        assert_eq!(resolve(105), 1);
    }

    #[test]
    fn sample_02() {
        assert_eq!(resolve(7), 0);
    }

    #[test]
    fn boundary_105() {
        assert_eq!(resolve(104), 0); // 105 の手前
    }

    #[test]
    fn boundary_135() {
        assert_eq!(resolve(134), 1);
        assert_eq!(resolve(135), 2);
    }

    #[test]
    fn smallest_n() {
        assert_eq!(resolve(1), 0);
    }

    #[test]
    fn largest_n() {
        assert_eq!(resolve(200), 5);
    }
}
