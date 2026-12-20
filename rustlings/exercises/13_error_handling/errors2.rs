// トークンでアイテムを買えるゲームを作っているとします。アイテムはすべて
// 5 トークンで、購入するたびに 1 トークンの手数料がかかります。
// プレイヤーが買いたい個数を入力すると、
// `total_cost` 関数がアイテムの合計金額を計算します。
// 個数はプレイヤーが入力するので、文字列として受け取ります。
// 数字以外の何が入力されるか分かりません！
//
// 今のところ、この関数はエラーの場合をまったく処理していません。
// やりたいのは次のことです。数ではない文字列に対して `total_cost` 関数を
// 呼ぶと、`ParseIntError` が返ります。その場合は、
// そのエラーを関数からすぐに返し、掛け算や足し算は
// しないようにします。
//
// 実装方法は少なくとも2通りあり、どちらも正しいのですが、
// 片方はずっと短く書けます！

use std::num::ParseIntError;

fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;

    // TODO: 上の説明どおりに、エラーの場合を処理してください。
    let qty = item_quantity.parse::<i32>();

    Ok(qty * cost_per_item + processing_fee)
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::IntErrorKind;

    #[test]
    fn item_quantity_is_a_valid_number() {
        assert_eq!(total_cost("34"), Ok(171));
    }

    #[test]
    fn item_quantity_is_an_invalid_number() {
        assert_eq!(
            total_cost("beep boop").unwrap_err().kind(),
            &IntErrorKind::InvalidDigit,
        );
    }
}
