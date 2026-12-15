// https://atcoder.jp/contests/sumitrust2019/tasks/sumitb2019_d
// 精選100問 #6 — 全探索:工夫して通り数を減らす全列挙

// 長さ N の数字の列 S(各文字は 0〜9)がある。
// S から N − 3 文字を消し、残った 3 文字を「順番を変えずに」並べて 3 桁の暗証番号にする。
// 作れる暗証番号は何種類あるか。
// (暗証番号は 0 から始まってもよい。同じ番号は何通りの消し方で作れても 1 種類と数える)
//
// 例(入力例 1: S = "0224"):
//   作れるのは 022, 024, 224 の 3 種類
//
// 考えどころ:
// - 「S から 3 文字を選ぶ」を全部試すと何通り? N ≤ 30000 で間に合う?
// - 見方を変えて、答えの候補(暗証番号)の方は何通りある?
//   候補を 1 つ決めたら、「S から作れるか」はどうやって確かめる? 何回かかる?
// 制約: 4 ≤ N ≤ 30000, S は長さ N の数字の列
//
// resolve: 返り値 = 作れる暗証番号の種類数
fn resolve(s: &str) -> usize {
    let mut count = 0;
    for i in 0..1000 {
        if contains(s, i) {
            count += 1;
        }
    }
    count
}

fn contains(s: &str, x: usize) -> bool {
    let v = [x / 100, (x % 100) / 10, x % 10];

    if let Some(v0) = s
        .chars()
        .position(|c| c.to_digit(10).unwrap() as usize == v[0])
    {
        if let Some(v1) = s[v0 + 1..]
            .chars()
            .position(|c| c.to_digit(10).unwrap() as usize == v[1])
        {
            if s[(v0 + v1 + 2)..]
                .chars()
                .any(|c| c.to_digit(10).unwrap() as usize == v[2])
            {
                return true;
            }
        }
    }
    false
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_01() {
        assert_eq!(contains("0224", 44), false);
    }

    // 期待値は Python の総当たり(itertools.combinations で 3 文字を選び、集合で数える)で検算済み
    #[test]
    fn sample_01() {
        assert_eq!(resolve("0224"), 3);
    }

    #[test]
    fn sample_02() {
        assert_eq!(resolve("123123"), 17);
    }

    #[test]
    fn sample_03() {
        assert_eq!(resolve("3141592653589793238"), 329);
    }

    #[test]
    fn all_same() {
        assert_eq!(resolve("0000"), 1); // 000 だけ
    }

    #[test]
    fn order_matters() {
        assert_eq!(resolve("1234"), 4); // 123, 124, 134, 234 (321 などは作れない)
        assert_eq!(resolve("9876543210"), 120); // 狭義単調減少の 3 桁だけ = 10C3
    }

    #[test]
    fn leading_zero() {
        assert_eq!(resolve("0001112223334445556667778889990"), 274);
    }

    #[test]
    fn largest() {
        // N = 30000。0〜9 が 3 周以上あるので 000〜999 の全部が作れる
        let s = "0123456789".repeat(3000);
        assert_eq!(resolve(&s), 1000);
    }
}
