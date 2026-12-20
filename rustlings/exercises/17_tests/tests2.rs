// ビットシフトを使って 2 のべき乗を計算します。
// `1 << n` は「2 の n 乗」と同じ意味です。
fn power_of_2(n: u8) -> u64 {
    1 << n
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn you_can_assert_eq() {
        // TODO: いくつかの値で `power_of_2` 関数をテストしてください。
        assert_eq!();
        assert_eq!();
        assert_eq!();
        assert_eq!();
    }
}
