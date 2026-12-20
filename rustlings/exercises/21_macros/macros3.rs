// TODO: マクロの定義をこのモジュールの外に出さずに、
// コンパイルエラーを直してください。
mod macros {
    macro_rules! my_macro {
        () => {
            println!("Check out my macro!");
        };
    }
}

fn main() {
    my_macro!();
}
