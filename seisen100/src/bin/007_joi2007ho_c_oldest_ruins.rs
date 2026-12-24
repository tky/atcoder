// https://atcoder.jp/contests/joi2007ho/tasks/joi2007ho_c
// 精選100問 #7 — 全探索:工夫して通り数を減らす全列挙

const MAX: i64 = 5000;

// 平面上に n 本の柱がある(座標は整数、同じ場所に 2 本はない)。
// 4 本の柱を 4 つの頂点とする正方形のうち、面積が最大のものを探し、その面積を答える。
// - 正方形の辺は座標軸に平行でなくてよい(斜めの正方形もあり)
// - 正方形が 1 つも作れなければ 0
//
// 例(入力例 1): (4,2),(5,2),(5,3),(4,3) は面積 1 の正方形。
//   (1,1),(4,0),(5,3),(2,4) は斜めの正方形で面積 10。これが最大なので答えは 10
//
// 考えどころ:
// - 4 本の組を全部試すと何通り? n ≤ 3000 で間に合う?
// - 正方形の頂点を 2 つ決めたら、残りの 2 つの位置は決まらない? 何通りの可能性がある?
//   (紙に描いてみるのがおすすめ。斜めの正方形で考える)
// - 「その位置に柱があるか」を速く確かめるには、柱の座標をどう持っておけばいい?
// - 面積は座標から整数のまま計算できる? (辺の長さそのものは整数とは限らない)
// 制約: 1 ≤ n ≤ 3000, 0 ≤ x, y ≤ 5000, 同じ座標の柱はない
//
// resolve: points[i] = 柱 i の座標 (x, y)。返り値 = 最大の面積(作れなければ 0)
fn resolve(points: &[(i64, i64)]) -> i64 {
    let mut map = vec![vec![false; (MAX + 1) as usize]; (MAX + 1) as usize];

    for &(x, y) in points {
        map[x as usize][y as usize] = true;
    }

    let mut area = 0;

    for i in 0..points.len() {
        let (x1, y1) = points[i];
        for j in i + 1..points.len() {
            let (x2, y2) = points[j];
            let dx = x2 - x1;
            let dy = y2 - y1;
            if let Some((x3, y3)) = within(x1 + dy, y1 - dx) {
                if let Some((x4, y4)) = within(x2 + dy, y2 - dx) {
                    if map[x3][y3] && map[x4][y4] {
                        area = area.max(dx * dx + dy * dy);
                    }
                }
            }
            if let Some((x3, y3)) = within(x1 - dy, y1 + dx) {
                if let Some((x4, y4)) = within(x2 - dy, y2 + dx) {
                    if map[x3][y3] && map[x4][y4] {
                        area = area.max(dx * dx + dy * dy);
                    }
                }
            }
        }
    }
    area
}

fn within(x: i64, y: i64) -> Option<(usize, usize)> {
    if x >= 0 && x <= MAX && y >= 0 && y <= MAX {
        return Some((x as usize, y as usize));
    }
    None
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    // 期待値は Python の 2 通りの解法(4 本組の総当たり / 2 点から残りを計算)で一致を確認済み
    #[test]
    fn sample_01() {
        let points = vec![
            (9, 4),
            (4, 3),
            (1, 1),
            (4, 2),
            (2, 4),
            (5, 8),
            (4, 0),
            (5, 3),
            (0, 5),
            (5, 2),
        ];
        assert_eq!(resolve(&points), 10);
    }

    #[test]
    fn too_few_points() {
        assert_eq!(resolve(&[(0, 0)]), 0);
        assert_eq!(resolve(&[(0, 0), (1, 0), (0, 1)]), 0);
    }

    #[test]
    fn unit_square() {
        assert_eq!(resolve(&[(0, 0), (1, 0), (0, 1), (1, 1)]), 1);
    }

    #[test]
    fn tilted_square() {
        // 辺のベクトルが (2, 1) の斜めの正方形。面積 = 2² + 1² = 5
        assert_eq!(resolve(&[(1, 0), (3, 1), (2, 3), (0, 2)]), 5);
    }

    #[test]
    fn rectangle_is_not_square() {
        assert_eq!(resolve(&[(0, 0), (2, 0), (0, 1), (2, 1)]), 0);
    }

    #[test]
    fn largest_coordinates() {
        assert_eq!(
            resolve(&[(0, 0), (5000, 0), (0, 5000), (5000, 5000)]),
            25_000_000
        );
    }

    #[test]
    fn random_small() {
        let points = vec![
            (0, 5),
            (4, 3),
            (4, 2),
            (0, 4),
            (2, 3),
            (0, 2),
            (2, 5),
            (2, 1),
            (0, 1),
            (5, 3),
            (3, 0),
            (0, 3),
            (1, 1),
            (3, 2),
        ];
        assert_eq!(resolve(&points), 13);
    }

    #[test]
    fn largest_n() {
        // 50 × 60 の格子に 3000 本。最大は一辺 49 の軸平行な正方形
        let mut points = Vec::new();
        for x in 0..50 {
            for y in 0..60 {
                points.push((x, y));
            }
        }
        assert_eq!(resolve(&points), 2401);
    }
    #[test]
    fn out_of_range_5001() {
        assert_eq!(resolve(&[(5000, 0), (5000, 1), (0, 0), (2, 1)]), 0);
    }
}
