// https://atcoder.jp/contests/s8pc-6/tasks/s8pc_6_b
// 精選100問 #8 — 全探索:工夫して通り数を減らす全列挙

// 数直線上に 1..=10^9 のマスがある(隣のマスまで 1 秒)。
// N 人の客がいて、客 i は マス A_i とマス B_i で買い物をする。
// 入口と出口を 1 つずつ好きなマスに置く(同じマスでもよい)。
// 客は 入口 → A_i → B_i → 出口 の順に最短で歩く。
// 全員の移動時間の合計の最小値を答える。
// - 1 <= N <= 30
// - 1 <= A_i < B_i <= 10^9
// - 答えは 32bit に収まらないことがある
//
// 例(入力例 1): 入口 5、出口 7 にすると各客は 2, 8, 8 秒で合計 18
fn resolve(customers: &[(i64, i64)]) -> i64 {
    let starts: Vec<i64> = customers.iter().map(|&(s, _)| s).collect();
    let ends: Vec<i64> = customers.iter().map(|&(_, e)| e).collect();

    let mut total_from_start = i64::MAX;
    for &s in &starts {
        let mut total = 0;
        for &(a, _) in customers {
            total += (a - s).abs();
        }
        total_from_start = total_from_start.min(total);
    }

    let mut total_to_end = i64::MAX;
    for &e in &ends {
        let mut total = 0;
        for &(_, b) in customers {
            total += (b - e).abs();
        }
        total_to_end = total_to_end.min(total);
    }

    let mut middle = 0;

    for &(a, b) in customers {
        middle += (b - a).abs();
    }
    middle + total_to_end + total_from_start
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_01() {
        assert_eq!(resolve(&[(5, 7), (2, 6), (8, 10)]), 18);
    }

    #[test]
    fn sample_02() {
        assert_eq!(
            resolve(&[(1, 71), (43, 64), (13, 35), (14, 54), (79, 85)]),
            334
        );
    }

    #[test]
    fn sample_03() {
        let customers = vec![
            (15004200, 341668840),
            (277786703, 825590503),
            (85505967, 410375631),
            (797368845, 930277710),
            (90107929, 763195990),
            (104844373, 888031128),
            (338351523, 715240891),
            (458782074, 493862093),
            (189601059, 534714600),
            (299073643, 971113974),
            (98291394, 443377420),
        ];
        assert_eq!(resolve(&customers), 8494550716);
    }

    // 1 人なら入口を A、出口を B に置けば B - A だけ歩く
    #[test]
    fn one_customer() {
        assert_eq!(resolve(&[(3, 10)]), 7);
    }
}
