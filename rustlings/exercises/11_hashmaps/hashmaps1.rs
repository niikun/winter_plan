// ハッシュマップの形で、果物のかごを定義する必要があります。キーは
// 果物の名前、値はその果物がかごに何個入っているかを表します。
// かごには、少なくとも3種類の異なる果物（例: りんご、バナナ、マンゴー）を
// 入れ、すべての果物の合計個数が
// 5 個以上になるようにしてください。

use std::collections::HashMap;

fn fruit_basket() -> HashMap<String, u32> {
    // TODO: ハッシュマップを宣言してください。
    // let mut basket =

    // バナナ2個は最初から入れてあります :)
    basket.insert(String::from("banana"), 2);

    // TODO: かごにもっと果物を入れてください。

    basket
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_least_three_types_of_fruits() {
        let basket = fruit_basket();
        assert!(basket.len() >= 3);
    }

    #[test]
    fn at_least_five_fruits() {
        let basket = fruit_basket();
        assert!(basket.values().sum::<u32>() >= 5);
    }
}
