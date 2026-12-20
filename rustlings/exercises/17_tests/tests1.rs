// テストは、コードが意図したとおりに動くことを
// 確かめるために重要です。

fn is_even(n: i64) -> bool {
    n % 2 == 0
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    // TODO: `is_even` をインポートしてください。ワイルドカードを使えば、
    // 外側のモジュールのすべてをインポートできます。

    #[test]
    fn you_can_assert() {
        // TODO: いくつかの値で `is_even` 関数をテストしてください。
        assert!();
        assert!();
    }
}
