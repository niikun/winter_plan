trait AppendBar {
    fn append_bar(self) -> Self;
}

// TODO: 文字列のベクターにトレイト `AppendBar` を実装してください。
// `append_bar` は、文字列 "Bar" をベクターに push するようにしてください。

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_vec_pop_eq_bar() {
        let mut foo = vec![String::from("Foo")].append_bar();
        assert_eq!(foo.pop().unwrap(), "Bar");
        assert_eq!(foo.pop().unwrap(), "Foo");
    }
}
