fn main() {
    my_macro!();
}

// TODO: このマクロの定義全体を移動して、コンパイルエラーを直してください。
macro_rules! my_macro {
    () => {
        println!("Check out my macro!");
    };
}
