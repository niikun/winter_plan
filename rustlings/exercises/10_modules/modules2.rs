// `use` と `as` キーワードを使えば、モジュールのパスをスコープに持ち込み、
// 別の名前を付けることもできます。

mod delicious_snacks {
    // TODO: 次の2つの `use` 文を、直してから追加してください。
    // use self::fruits::PEAR as ???;
    // use self::veggies::CUCUMBER as ???;

    mod fruits {
        pub const PEAR: &str = "Pear";
        pub const APPLE: &str = "Apple";
    }

    mod veggies {
        pub const CUCUMBER: &str = "Cucumber";
        pub const CARROT: &str = "Carrot";
    }
}

fn main() {
    println!(
        "favorite snacks: {} and {}",
        delicious_snacks::fruit,
        delicious_snacks::veggie,
    );
}
