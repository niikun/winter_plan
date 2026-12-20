fn factorial(num: u64) -> u64 {
    // TODO: `num` の階乗を返すように、この関数を完成させてください。階乗は
    // `1 * 2 * 3 * … * num` と定義されます。
    // https://en.wikipedia.org/wiki/Factorial
    //
    // 次のものは使わないこと:
    // - 早期リターン（`return` キーワードを明示的に使うもの）
    // なるべく使わないこと:
    // - 命令型のループ（for/while）
    // - 追加の変数
    // さらに挑戦したい人は、次のものも使わないこと:
    // - 再帰
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_of_0() {
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn factorial_of_1() {
        assert_eq!(factorial(1), 1);
    }
    #[test]
    fn factorial_of_2() {
        assert_eq!(factorial(2), 2);
    }

    #[test]
    fn factorial_of_4() {
        assert_eq!(factorial(4), 24);
    }
}
