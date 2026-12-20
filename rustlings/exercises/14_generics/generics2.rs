// この強力なラッパーは、正の整数値を保存する機能を提供します。
// TODO: ジェネリクスを使って、どんな型でも包めるように書き直してください。
struct Wrapper {
    value: u32,
}

// TODO: 構造体の実装を、包まれる値についてジェネリックになるよう修正してください。
impl Wrapper {
    fn new(value: u32) -> Self {
        Wrapper { value }
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_u32_in_wrapper() {
        assert_eq!(Wrapper::new(42).value, 42);
    }

    #[test]
    fn store_str_in_wrapper() {
        assert_eq!(Wrapper::new("Foo").value, "Foo");
    }
}
