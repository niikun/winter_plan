// この関数の呼び出しは、`string_slice` か `string` の呼び出しに置き換えてください。
fn placeholder() {}

fn string_slice(arg: &str) {
    println!("{arg}");
}

fn string(arg: String) {
    println!("{arg}");
}

// TODO: ここにいくつかの値があります。`String` のものも `&str` のものもあります。
// 各値がどちらだと思うかに応じて、`placeholder(…)` を
// `string_slice(…)` か `string(…)` に置き換えてください。
fn main() {
    placeholder("blue");

    placeholder("red".to_string());

    placeholder(String::from("hi"));

    placeholder("rust is fun!".to_owned());

    placeholder("nice weather".into());

    placeholder(format!("Interpolation {}", "Station"));

    // 警告: これはバイト単位のインデックスで、文字単位ではありません。
    // 文字単位のインデックスは `s.chars().nth(INDEX)` でできます。
    placeholder(&String::from("abc")[0..1]);

    placeholder("  hello there ".trim());

    placeholder("Happy Monday!".replace("Mon", "Tues"));

    placeholder("mY sHiFt KeY iS sTiCkY".to_lowercase());
}
