// Rust のコンパイラは、渡された参照が有効かどうかを
// 検査する方法を知る必要があります。そうすれば、参照が使われる前に
// スコープを抜けてしまう危険があるときに、プログラマに知らせられます。
// 参照は借用であり、データを所有しないことを思い出してください。所有者がスコープを抜けたらどうなるでしょう？

// TODO: 関数のシグネチャを更新して、コンパイルエラーを直してください。
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("abcd", "123"), "abcd");
        assert_eq!(longest("abc", "1234"), "1234");
    }
}
