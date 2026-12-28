#![allow(clippy::ptr_arg)]

// TODO: 参照（文字 `&`）の追加と削除だけで、
// コンパイルエラーを直してください。

// 所有権を取らないこと
fn get_char(data: &String) -> char {
    data.chars().last().unwrap()
}

// 所有権を取ること
fn string_uppercase(mut data: String) {
    data = data.to_uppercase();

    println!("{data}");
}

fn main() {
    let data = "Rust is great!".to_string();

    get_char(&data);

    string_uppercase(data);
}
