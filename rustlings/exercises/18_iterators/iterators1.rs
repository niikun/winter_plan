// コレクション内の要素を操作するとき、イテレータは欠かせません。
// このモジュールで、イテレータの使い方の基本的な形と、
// イテレータで扱えるコレクションの要素を順にたどる方法に慣れましょう。

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    #[test]
    fn iterators() {
        let my_fav_fruits = ["banana", "custard apple", "avocado", "peach", "raspberry"];

        // TODO: 配列に対するイテレータを作ってください。
        let mut fav_fruits_iterator = todo!();

        assert_eq!(fav_fruits_iterator.next(), Some(&"banana"));
        assert_eq!(fav_fruits_iterator.next(), todo!()); // TODO: `todo!()` を置き換えてください
        assert_eq!(fav_fruits_iterator.next(), Some(&"avocado"));
        assert_eq!(fav_fruits_iterator.next(), todo!()); // TODO: `todo!()` を置き換えてください
        assert_eq!(fav_fruits_iterator.next(), Some(&"raspberry"));
        assert_eq!(fav_fruits_iterator.next(), todo!()); // TODO: `todo!()` を置き換えてください
    }
}
