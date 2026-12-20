fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    #[test]
    fn slice_out_of_array() {
        let a = [1, 2, 3, 4, 5];

        // TODO: テストが通るように、配列 `a` から `nice_slice` というスライスを取り出してください。
        // let nice_slice = ???

        assert_eq!([2, 3, 4], nice_slice);
    }
}
