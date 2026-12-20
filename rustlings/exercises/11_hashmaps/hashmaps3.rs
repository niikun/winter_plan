// サッカーの試合のスコアのリスト（1行に1試合）が与えられます。各行は
// "<チーム1の名前>,<チーム2の名前>,<チーム1の得点>,<チーム2の得点>" の形式です。
// 例: "England,France,4,2"（イングランドが 4 点、フランスが 2 点）。
//
// チーム名、そのチームの総得点、
// そのチームの総失点を含む
// スコア表を作ってください。

use std::collections::HashMap;

// チームの得点の詳細を保存する構造体。
#[derive(Default)]
struct TeamScores {
    goals_scored: u8,
    goals_conceded: u8,
}

fn build_scores_table(results: &str) -> HashMap<&str, TeamScores> {
    // チーム名がキー、対応する構造体が値です。
    let mut scores = HashMap::<&str, TeamScores>::new();

    for line in results.lines() {
        let mut split_iterator = line.split(',');
        // 注意: まだエラー処理を扱っていないので `unwrap` を使っています。
        let team_1_name = split_iterator.next().unwrap();
        let team_2_name = split_iterator.next().unwrap();
        let team_1_score: u8 = split_iterator.next().unwrap().parse().unwrap();
        let team_2_score: u8 = split_iterator.next().unwrap().parse().unwrap();

        // TODO: 取り出した情報でスコア表を埋めてください。
        // チーム1の得点は、チーム2の失点になることに注意してください。
        // 同様に、チーム2の得点は
        // チーム1の失点になります。
    }

    scores
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESULTS: &str = "England,France,4,2
France,Italy,3,1
Poland,Spain,2,0
Germany,England,2,1
England,Spain,1,0";

    #[test]
    fn build_scores() {
        let scores = build_scores_table(RESULTS);

        assert!(["England", "France", "Germany", "Italy", "Poland", "Spain"]
            .into_iter()
            .all(|team_name| scores.contains_key(team_name)));
    }

    #[test]
    fn validate_team_score_1() {
        let scores = build_scores_table(RESULTS);
        let team = scores.get("England").unwrap();
        assert_eq!(team.goals_scored, 6);
        assert_eq!(team.goals_conceded, 4);
    }

    #[test]
    fn validate_team_score_2() {
        let scores = build_scores_table(RESULTS);
        let team = scores.get("Spain").unwrap();
        assert_eq!(team.goals_scored, 0);
        assert_eq!(team.goals_conceded, 3);
    }
}
