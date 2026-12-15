# 分野別 初中級者が解くべき過去問精選 100 問 — 消し込み表

出典: E869120「レッドコーダーが教える、競プロ・AtCoder上達のガイドライン【中級編】」
https://qiita.com/e869120/items/eb50fdaece12be418faa

方針(2026-12-10 決定): **1番から順にやる**。作法はこれまで通り
`src/bin/<問題>.rs` に resolve() + テスト、ヒント先行、警告ゼロでコミット。
AOJ の問題も AtCoder と同じくローカルで解く(resolve+テスト方式なので提出不要)。

進捗: **8 / 100**(うち6問は過去の学習で解決済み)

## 全探索:全列挙
- [x] 1. ITP1_7_B - How Many Ways? (AOJ) (seisen100/001_itp1_7_b_how_many_ways)
- [x] 2. ABC106 B - 105 (seisen100/002_abc106_b_105)
- [x] 3. ABC122 B - ATCoder
- [x] 4. パ研杯2019 C - カラオケ

## 全探索:工夫して通り数を減らす全列挙
- [x] 5. ABC095 C - Half and Half
- [x] 6. 三井住友信託銀行2019 D - Lucky PIN
- [ ] 7. JOI 2007 本選 3 - 最古の遺跡
- [ ] 8. Square869120 #6 B - AtCoder Markets
- [ ] 9. JOI 2008 予選 4 - 星座探し

## 全探索:ビット全探索
- [ ] 10. ALDS_5_A - 総当たり (AOJ)
- [ ] 11. ABC128 C - Switches
- [ ] 12. ABC002 D - 派閥
- [ ] 13. JOI 2008 予選 5 - おせんべい
- [ ] 14. Square869120 #4 B - Buildings are Colorful!

## 全探索:順列全探索
- [ ] 15. ABC145 C - Average Length
- [ ] 16. ABC150 C - Count Order
- [ ] 17. ALDS_13_A - 8 クイーン問題 (AOJ)

## 二分探索
- [ ] 18. ALDS_4_B - 二分探索 (AOJ)
- [ ] 19. JOI 2009 本選 2 - ピザ
- [x] 20. ABC077 C - Snuke Festival (binary_search/abc077_c)
- [x] 21. ABC023 D - 射撃王 (binary_search/abc023_d)
- [ ] 22. ARC054 B - ムーアの法則
- [ ] 23. JOI 2008 本選 3 - ダーツ

## 深さ優先探索
- [ ] 24. ALDS_11_B - 深さ優先探索 (AOJ)
- [ ] 25. AOJ 1160 - 島はいくつある?
- [x] 26. ABC138 D - Ki (graph/abc138_d)
- [ ] 27. JOI 2009 予選 4 - 薄氷渡り

## 幅優先探索
- [ ] 28. ALDS_11_C - 幅優先探索 (AOJ)
- [x] 29. ABC007 C - 幅優先探索 (graph/abc007_c)
- [ ] 30. JOI 2011 予選 5 - チーズ
- [ ] 31. JOI 2012 予選 5 - イルミネーション
- [ ] 32. AOJ 1166 - 迷図と命ず
- [ ] 33. ABC088 D - Grid Repainting

## 動的計画法:ナップザック DP
- [ ] 34. ALDS_10_A - フィボナッチ数 (AOJ)
- [ ] 35. DPL_1_B - 0,1ナップザック問題 (AOJ)
- [ ] 36. DPL_1_C - ナップザック問題 (AOJ)
- [ ] 37. DPL_1_A - コイン問題 (AOJ)
- [ ] 38. ALDS_10_C - 最長共通部分列 (AOJ)
- [ ] 39. JOI 2011 予選 4 - 1 年生
- [ ] 40. JOI 2012 予選 4 - パスタ
- [ ] 41. JOI 2013 予選 4 - 暑い日々
- [ ] 42. JOI 2015 予選 4 - シルクロード
- [ ] 43. パ研杯2019 D - パ研軍旗
- [ ] 44. AOJ 1167 - ポロック予想
- [ ] 45. AOJ 2199 - 差分パルス符号変調

## 動的計画法:区間 DP
- [ ] 46. ALDS_10_B - 連鎖行列積 (AOJ)
- [ ] 47. JOI 2015 本選 2 - ケーキの切り分け 2
- [ ] 48. AOJ 1611 - ダルマ落とし

## 動的計画法:bit DP
- [ ] 49. DPL_2_A - 巡回セールスマン問題 (AOJ)
- [ ] 50. Square869120 #1 G - Revenge of Traveling Salesman Problem
- [ ] 51. JOI 2014 予選 4 - 部活のスケジュール表
- [ ] 52. JOI 2017 予選 4 - ぬいぐるみの整理

## 動的計画法:その他
- [ ] 53. DPL_1_D - 最長増加部分列 (AOJ)
- [ ] 54. ABC006 D - トランプ挿入ソート
- [ ] 55. ABC134 E - Sequence Decomposing

## 最短経路問題:ダイクストラ法
- [ ] 56. GRL_1_A - 単一始点最短経路 (AOJ)
- [ ] 57. JOI 2008 予選 6 - 船旅
- [ ] 58. JOI 2016 予選 5 - ゾンビ島
- [ ] 59. JOI 2014 予選 5 - タクシー

## 最短経路問題:ワーシャルフロイド法
- [ ] 60. GRL_1_C - 全点対間最短経路 (AOJ)
- [ ] 61. ABC012 D - バスと避けられない運命
- [ ] 62. ABC079 D - Wall
- [ ] 63. ABC074 D - Restoring Road Network

## 最小全域木問題
- [ ] 64. GRL_2_A - 最小全域木 (AOJ)
- [ ] 65. JOI 2010 春合宿 - Finals
- [ ] 66. AOJ 1127 - Building a Space Station
- [ ] 67. ABC065 D - Built?

## 高速な素数判定法
- [ ] 68. NTL_1_A - 素因数分解 (AOJ)
- [ ] 69. ABC084 D - 2017-like Number

## 高速なべき乗計算
- [ ] 70. NTL_1_B - べき乗 (AOJ)
- [ ] 71. Square869120 #1 E - 散歩

## 逆元を使う問題
- [ ] 72. ABC034 C - 経路
- [ ] 73. ABC145 D - Knight
- [ ] 74. ABC021 D - 多重ループ
- [ ] 75. ABC149 F - Surrounded Nodes

## 累積和
- [ ] 76. 日経2019本戦 A - Abundant Resources
- [ ] 77. JOI 2010 本選 1 - 旅人
- [ ] 78. JOI 2011 本選 1 - 惑星探査
- [ ] 79. ABC106 D - AtCoder Express 2
- [ ] 80. GigaCode 2019 D - 家の建設
- [ ] 81. ABC014 C - AtColor
- [ ] 82. AOJ 2013 - 大崎
- [ ] 83. JOI 2015 本選 1 - 鉄道運賃
- [ ] 84. JOI 2012 本選 4 - 釘

## Union-Find
- [ ] 85. DSL_1_A - 互いに素な集合 (AOJ)
- [x] 86. ABC075 C - Bridge (graph/abc075_c)
- [x] 87. ABC120 D - Decayed Bridges (graph/abc120_d)

## その他のテクニック
- [ ] 88. JOI 2008 本選 1 - 碁石ならべ
- [ ] 89. JOI 2013 本選 1 - 電飾
- [ ] 90. Square869120 #5 B - Emblem (幾何)
- [ ] 91. ABC144 D - Water Bottle (幾何)

## 実装問題
- [ ] 92. AOJ 1193 - 連鎖消滅パズル
- [ ] 93. Square869120 #3 B - 石落としゲーム
- [ ] 94. AOJ 1149 - ケーキカット

## 数学的な問題
- [ ] 95. ABC149 B - Greedy Takahashi
- [ ] 96. ABC139 D - ModSum
- [ ] 97. ABC150 D - Semi Common Multiple
- [ ] 98. 三井住友信託銀行2019 E - Colorful Hats 2
- [ ] 99. DDCC2020 予選 D - Digit Sum Replace
- [ ] 100. Tenka1 2018 Beginner D - Crossing
