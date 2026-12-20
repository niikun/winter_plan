// これは、前の問題の `total_cost` 関数の完成版を使おうとしている
// プログラムです。でも動きません！
// なぜでしょうか？ 直すには何をすればよいでしょうか？

use std::num::ParseIntError;

// この関数は変更しないこと。
fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;
    let qty = item_quantity.parse::<i32>()?;

    Ok(qty * cost_per_item + processing_fee)
}

// TODO: `main` 関数のシグネチャと本体を変更して、
// コンパイルエラーを直してください。
fn main() {
    let mut tokens = 100;
    let pretend_user_input = "8";

    // この行は変更しないこと。
    let cost = total_cost(pretend_user_input)?;

    if cost > tokens {
        println!("You can't afford that many!");
    } else {
        tokens -= cost;
        println!("You now have {tokens} tokens.");
    }
}
