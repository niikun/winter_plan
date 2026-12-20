// これは次の章のクイズです:
// - 変数
// - 関数
// - If
//
// メアリーはりんごを買います。りんごの価格は次のように計算されます:
// - りんご 1 個は 2 rustbucks です。
// - ただし、メアリーが 40 個を超えるりんごを買う場合は、注文全体で
// りんご 1 個あたりの価格が 1 rustbuck だけになります！

// TODO: 買ったりんごの個数を受け取って、注文の価格を
// 計算する関数を書いてください。
// fn calculate_price_of_apples(???) -> ??? { ??? }

fn main() {
    // ここで自由に試してみても構いません。
}

// テストは変更しないこと！
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_test() {
        assert_eq!(calculate_price_of_apples(35), 70);
        assert_eq!(calculate_price_of_apples(40), 80);
        assert_eq!(calculate_price_of_apples(41), 41);
        assert_eq!(calculate_price_of_apples(65), 65);
    }
}
