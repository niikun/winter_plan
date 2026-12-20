# Option

Option 型は、あるかもしれない値を表します。すべての Option は、値を含む Some か、含まない None のどちらかです。
Option 型は Rust のコードで非常によく使われ、次のようにさまざまな用途があります:

- 初期値
- 入力の全範囲では定義されない関数（部分関数）の戻り値
- 単純なエラーを報告するための戻り値（エラー時に None を返す）
- 省略可能な構造体のフィールド
- 貸し出したり「取り出したり」できる構造体のフィールド
- 省略可能な関数の引数
- null を許すポインタ
- 難しい状況から値を入れ替えて抜け出す

## 参考資料

- [Option Enum Format](https://doc.rust-lang.org/book/ch10-01-syntax.html#in-enum-definitions)
- [Option Module Documentation](https://doc.rust-lang.org/std/option/)
- [Option Enum Documentation](https://doc.rust-lang.org/std/option/enum.Option.html)
- [if let](https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html)
- [while let](https://doc.rust-lang.org/rust-by-example/flow_control/while_let.html)
