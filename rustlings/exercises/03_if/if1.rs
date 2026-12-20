fn bigger(a: i32, b: i32) -> i32 {
    // TODO: 大きいほうの数を返すように、この関数を完成させてください！
    // 2つの数が等しい場合は、どちらを返しても構いません。
    // 次のものは使わないこと:
    // - 別の関数呼び出し
    // - 追加の変数
    if a >= b {
        a
    } else {
        b
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

// 今はこれは気にしなくて大丈夫です :)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_is_bigger_than_eight() {
        assert_eq!(10, bigger(10, 8));
    }

    #[test]
    fn fortytwo_is_bigger_than_thirtytwo() {
        assert_eq!(42, bigger(32, 42));
    }

    #[test]
    fn equal_numbers() {
        assert_eq!(42, bigger(42, 42));
    }
}
