// AsRef と AsMut は、低コストな参照から参照への変換を可能にします。詳しくは
// https://doc.rust-lang.org/std/convert/trait.AsRef.html と
// https://doc.rust-lang.org/std/convert/trait.AsMut.html をそれぞれ読んでください。

// 与えられた引数のバイト数（文字数ではない）を求める
// （`.len()` は文字列のバイト数を返します）。
// TODO: トレイト境界として `AsRef` トレイトを適切に追加してください。
fn byte_counter<T>(arg: T) -> usize {
    arg.as_ref().len()
}

// 与えられた引数の文字数（バイト数ではない）を求める。
// TODO: トレイト境界として `AsRef` トレイトを適切に追加してください。
fn char_counter<T>(arg: T) -> usize {
    arg.as_ref().chars().count()
}

// `as_mut()` を使って数を 2 乗する。
// TODO: 適切なトレイト境界を追加してください。
fn num_sq<T>(arg: &mut T) {
    // TODO: 関数の本体を実装してください。
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_counts() {
        let s = "Café au lait";
        assert_ne!(char_counter(s), byte_counter(s));
    }

    #[test]
    fn same_counts() {
        let s = "Cafe au lait";
        assert_eq!(char_counter(s), byte_counter(s));
    }

    #[test]
    fn different_counts_using_string() {
        let s = String::from("Café au lait");
        assert_ne!(char_counter(s.clone()), byte_counter(s));
    }

    #[test]
    fn same_counts_using_string() {
        let s = String::from("Cafe au lait");
        assert_eq!(char_counter(s.clone()), byte_counter(s));
    }

    #[test]
    fn mut_box() {
        let mut num: Box<u32> = Box::new(3);
        num_sq(&mut num);
        assert_eq!(*num, 9);
    }
}
