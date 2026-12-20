// このクイズでは次のことを確認します:
// - ジェネリクス
// - トレイト
//
// 架空の魔法学校では、Rust で書かれた新しい成績表の作成システムを
// 導入しました！ 現在、このシステムは、生徒の成績が数値（例: 1.0 -> 5.5）で
// 表される成績表しか作れません。しかし
// 学校はアルファベットの成績（A+ -> F-）も発行しており、
// どちらの種類の成績表も印刷できる必要があります！
//
// 構造体 `ReportCard` と impl ブロックに必要な変更を加えて、
// 数値の成績表に加えて、アルファベットの成績表にも対応させてください。

// TODO: 上の説明どおりに構造体を調整してください。
struct ReportCard {
    grade: f32,
    student_name: String,
    student_age: u8,
}

// TODO: 上の説明どおりに impl ブロックを調整してください。
impl ReportCard {
    fn print(&self) -> String {
        format!(
            "{} ({}) - achieved a grade of {}",
            &self.student_name, &self.student_age, &self.grade,
        )
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_numeric_report_card() {
        let report_card = ReportCard {
            grade: 2.1,
            student_name: "Tom Wriggle".to_string(),
            student_age: 12,
        };
        assert_eq!(
            report_card.print(),
            "Tom Wriggle (12) - achieved a grade of 2.1",
        );
    }

    #[test]
    fn generate_alphabetic_report_card() {
        let report_card = ReportCard {
            grade: "A+",
            student_name: "Gary Plotter".to_string(),
            student_age: 11,
        };
        assert_eq!(
            report_card.print(),
            "Gary Plotter (11) - achieved a grade of A+",
        );
    }
}
