// Clippy は、コードを解析して、よくある間違いを見つけたり
// Rust のコードを改善したりするための、lint の集まりです。
//
// これらの問題では、Clippy の警告があるとコンパイルに失敗します。
// 出力される Clippy の提案を確認して、問題を解いてください。

fn main() {
    // TODO: この行の Clippy の lint を直してください。
    let pi = 3.14;
    let radius: f32 = 5.0;

    let area = pi * radius.powi(2);

    println!("The area of a circle with radius {radius:.2} is {area:.5}");
}
