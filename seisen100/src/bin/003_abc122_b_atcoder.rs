// https://atcoder.jp/contests/abc122/tasks/abc122_b
// 精選100問 #3 — 全探索:全列挙

use std::matches;

// 英大文字からなる文字列 S が与えられる。
// S の部分文字列のうち、ACGT 文字列であるものの最長の長さを求める。
//
// - ACGT 文字列 = A, C, G, T 以外の文字を含まない文字列
// - 部分文字列 = S の先頭から 0 文字以上、末尾から 0 文字以上を取り除いた文字列
//   (つまり S の中の「連続した」一区間。とびとびに拾ったものは違う)
//   空文字列も部分文字列なので、答えは 0 のこともある
//
// 考えどころ:
// - 「連続した一区間」は何個ある? 区間の始まりと終わりで決まるなら、どう列挙する?
// - |S| ≤ 10 で、全区間を調べて、それぞれ全文字をチェックしたら何回? 間に合う?
// 制約: S は長さ 1 以上 10 以下の文字列, S の各文字は英大文字
//
// resolve: 返り値 = ACGT 文字列である部分文字列の最長の長さ
fn resolve(s: &str) -> usize {
    let s = s.as_bytes();
    let mut length = 0;
    let mut max_length = 0;
    for &c in s {
        if matches!(c, b'A' | b'C' | b'G' | b'T') {
            length += 1;
        } else {
            max_length = max_length.max(length);
            length = 0;
        }
    }
    max_length.max(length)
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
        assert_eq!(resolve("ATCODER"), 3); // ATC
    }

    #[test]
    fn sample_02() {
        assert_eq!(resolve("HATAGAYA"), 5); // ATAGA
    }

    #[test]
    fn sample_03() {
        assert_eq!(resolve("SHINJUKU"), 0);
    }

    #[test]
    fn single_char() {
        assert_eq!(resolve("A"), 1);
        assert_eq!(resolve("B"), 0);
    }

    #[test]
    fn whole_string() {
        assert_eq!(resolve("ACGTACGTAC"), 10); // 最大長で全部 ACGT
    }

    #[test]
    fn at_edges() {
        assert_eq!(resolve("XACGT"), 4); // 末尾まで続く
        assert_eq!(resolve("ACGTX"), 4); // 先頭から始まる
        assert_eq!(resolve("ACGTZACGTA"), 5); // 後ろの方が長い
    }

    #[test]
    fn alternating() {
        assert_eq!(resolve("AXCXGXTXAX"), 1); // 1 文字ずつ途切れる
    }
}
