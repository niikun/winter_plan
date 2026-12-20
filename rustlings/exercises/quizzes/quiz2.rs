// これは次の章のクイズです:
// - 文字列
// - ベクター
// - ムーブセマンティクス
// - モジュール
// - 列挙型
//
// 関数の形で小さな機械を作りましょう。入力として、文字列とコマンドの
// リストを渡します。コマンドは、文字列にどの操作を
// 適用するかを決めます。次のいずれかです:
// - 文字列を大文字にする
// - 文字列の前後の空白を取り除く
// - 文字列に "bar" を指定した回数だけ追加する
//
// 具体的な形は次のとおりです:
// - 入力は、長さ 2 のタプルのベクターで、
//   最初の要素が文字列、2番目がコマンドです。
// - 出力は、文字列のベクターです。

enum Command {
    Uppercase,
    Trim,
    Append(usize),
}

mod my_module {
    use super::Command;

    // TODO: 上の説明どおりに関数を完成させてください。
    // pub fn transformer(input: ???) -> ??? { ??? }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    // TODO: `transformer` をスコープに入れるには、何をインポートする必要がありますか？
    // use ???;
    use super::Command;

    #[test]
    fn it_works() {
        let input = vec![
            ("hello".to_string(), Command::Uppercase),
            (" all roads lead to rome! ".to_string(), Command::Trim),
            ("foo".to_string(), Command::Append(1)),
            ("bar".to_string(), Command::Append(5)),
        ];
        let output = transformer(input);

        assert_eq!(
            output,
            [
                "HELLO",
                "all roads lead to rome!",
                "foobar",
                "barbarbarbarbarbar",
            ]
        );
    }
}
