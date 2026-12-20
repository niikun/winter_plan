fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    #[test]
    fn indexing_tuple() {
        let numbers = (1, 2, 3);

        // TODO: タプルのインデックスを使って `numbers` の2番目の要素にアクセスし、
        // `second` という変数に代入してください。
        // let second = ???;

        assert_eq!(second, 2, "This is not the 2nd number in the tuple!");
    }
}
