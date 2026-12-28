use std::{collections::HashSet, unreachable};

// https://atcoder.jp/contests/joi2008yo/tasks/joi2008yo_d
// 精選100問 #9 — 全探索:工夫して通り数を減らす全列挙

// 探したい星座(m 個の星)と、星空の写真(n 個の星)の座標が与えられる。
// 写真の中には星座と同じ形・向き・大きさのものがちょうど 1 つ含まれている。
// 写真には星座と関係ない星も写っている。
// 星座の座標を (dx, dy) だけ平行移動すると写真の中の星座に重なる。その (dx, dy) を答える。
// - 1 <= m <= 200
// - 1 <= n <= 1000
// - 座標は 0 以上 1,000,000 以下の整数。同じリストの中に同じ位置の星はない
//
// 例(入力例 1): 星座を x 方向に +2、y 方向に -3 動かすと写真の中の星座に重なる
fn resolve(constellation: &[(i64, i64)], photo: &[(i64, i64)]) -> (i64, i64) {
    let set: HashSet<(i64, i64)> = photo.iter().copied().collect();

    let base = constellation[0];

    for &(x, y) in photo {
        let dx = x - base.0;
        let dy = y - base.1;

        if constellation
            .iter()
            .all(|&(x0, y0)| set.contains(&(x0 + dx, y0 + dy)))
        {
            return (dx, dy);
        }
    }
    unreachable!()
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_01() {
        let constellation = vec![(8, 5), (6, 4), (4, 3), (7, 10), (0, 10)];
        let photo = vec![
            (10, 5),
            (2, 7),
            (9, 7),
            (8, 10),
            (10, 2),
            (1, 2),
            (8, 1),
            (6, 7),
            (6, 0),
            (0, 9),
        ];
        assert_eq!(resolve(&constellation, &photo), (2, -3));
    }

    #[test]
    fn sample_02() {
        let constellation = vec![
            (904207, 809784),
            (845370, 244806),
            (499091, 59863),
            (638406, 182509),
            (435076, 362268),
        ];
        let photo = vec![
            (757559, 866424),
            (114810, 239537),
            (519926, 989458),
            (461089, 424480),
            (674361, 448440),
            (81851, 150384),
            (459107, 795405),
            (299682, 6700),
            (254125, 362183),
            (50795, 541942),
        ];
        assert_eq!(resolve(&constellation, &photo), (-384281, 179674));
    }
}
