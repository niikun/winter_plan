// このお店ではセール中で、価格が偶数なら 10 Rustbucks 引き、
// 奇数なら 3 Rustbucks 引きになります。
// 関数の本体は気にしなくて大丈夫です。今は
// シグネチャだけが対象です。

fn is_even(num: i64) -> bool {
    num % 2 == 0
}

// TODO: 関数のシグネチャを直してください。
fn sale_price(price: i64) -> i64{
    if is_even(price) {
        price - 10
    } else {
        price - 3
    }
}

fn main() {
    let original_price = 51;
    println!("Your sale price is {}", sale_price(original_price));
}
