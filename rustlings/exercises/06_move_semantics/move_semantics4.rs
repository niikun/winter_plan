fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    // TODO: テスト内の行の順序を入れ替えるだけで、コンパイルエラーを直してください。
    // 行の追加・変更・削除はしないこと。
    #[test]
    fn move_semantics4() {
        let mut x = Vec::new();
        let y = &mut x;
        let z = &mut x;
        y.push(42);
        z.push(13);
        assert_eq!(x, [42, 13]);
    }
}
