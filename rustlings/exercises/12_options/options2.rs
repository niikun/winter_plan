fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    #[test]
    fn simple_option() {
        let target = "rustlings";
        let optional_target = Some(target);

        // TODO: これを、値が `Some` の if-let 文にしてください。
        word = optional_target {
            assert_eq!(word, target);
        }
    }

    #[test]
    fn layered_option() {
        let range = 10;
        let mut optional_integers: Vec<Option<i8>> = vec![None];

        for i in 1..=range {
            optional_integers.push(Some(i));
        }

        let mut cursor = range;

        // TODO: これを while-let 文にしてください。`Vec::pop()` は
        // `Option` をもう一層追加することを思い出してください。if-let 文と while-let 文では
        // ネストしたパターンマッチができます。
        integer = optional_integers.pop() {
            assert_eq!(integer, cursor);
            cursor -= 1;
        }

        assert_eq!(cursor, 0);
    }
}
