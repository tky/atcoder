// https://atcoder.jp/contests/abc095/tasks/arc096_a
// 精選100問 #5 — 全探索:工夫して通り数を減らす全列挙

// ピザが 3 種類ある。
// - A ピザ: A 円
// - B ピザ: B 円
// - AB ピザ: C 円(半分が A ピザ、半分が B ピザ)
// AB ピザを 2 枚買って組み替えると、A ピザ 1 枚と B ピザ 1 枚になる。
// A ピザを X 枚、B ピザを Y 枚用意したい。最小で何円かかるか。
// (必要より多く用意してもよい)
//
// 例(入力例 1: A=1500, B=2000, C=1600, X=3, Y=2):
//   AB ピザ 4 枚(6400 円)→ A 2 枚 + B 2 枚。足りない A 1 枚を 1500 円で買う。合計 7900 円
//
// 考えどころ:
// - 買い方は「A を何枚、B を何枚、AB を何枚」の 3 つの数で決まる。
//   3 つ全部を総当たりすると何通り? 間に合う?
// - 3 つのうち 1 つを決めると、残り 2 つは「一番安い選び方」が自動で決まらない?
//   どれを決めるのがいい?
// - 決めた 1 つは、いくつまで試せば十分?
// 制約: 1 ≤ A, B, C ≤ 5000, 1 ≤ X, Y ≤ 10^5, 入力は全て整数
//
// resolve: 返り値 = 最小の金額(円)
fn resolve(a: u64, b: u64, c: u64, x: u64, y: u64) -> u64 {
    let mut amount = u64::MAX;
    for k in 0..=x.max(y) {
        amount = amount.min(a * x.saturating_sub(k) + b * y.saturating_sub(k) + 2 * k * c);
    }
    amount
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    // 期待値は Python の総当たり(AB ピザの枚数を 0..=2*max(X,Y) で全部試す)で検算済み
    #[test]
    fn sample_01() {
        assert_eq!(resolve(1500, 2000, 1600, 3, 2), 7900);
    }

    #[test]
    fn sample_02() {
        assert_eq!(resolve(1500, 2000, 1900, 3, 2), 8500); // AB を使わない方が安い
    }

    #[test]
    fn sample_03() {
        // AB 200000 枚。A は 10000 枚余る
        assert_eq!(resolve(1500, 2000, 500, 90000, 100000), 100_000_000);
    }

    #[test]
    fn ab_only_when_cheap() {
        // 2C = 600 < A + B = 1010 → 全部 AB で 5 組
        assert_eq!(resolve(10, 1000, 300, 5, 5), 3000);
    }

    #[test]
    fn ab_for_the_overlap_only() {
        // AB 2 枚(600 円)で A 1 + B 1、残りの B 6 枚は単品(60 円)
        assert_eq!(resolve(1000, 10, 300, 1, 7), 660);
    }

    #[test]
    fn tie() {
        // 単品でも AB でも 200 円
        assert_eq!(resolve(100, 100, 100, 1, 1), 200);
    }

    #[test]
    fn largest() {
        assert_eq!(resolve(1, 1, 5000, 100_000, 100_000), 200_000); // 単品が安い
        assert_eq!(resolve(5000, 5000, 1, 100_000, 100_000), 200_000); // AB が安い
        assert_eq!(resolve(5000, 5000, 5000, 100_000, 100_000), 1_000_000_000);
    }
}
