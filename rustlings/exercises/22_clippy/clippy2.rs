fn main() {
    let mut res = 42;
    let option = Some(12);
    // TODO: Clippy の lint を直してください。
    for x in option {
        res += x;
    }

    println!("{res}");
}
