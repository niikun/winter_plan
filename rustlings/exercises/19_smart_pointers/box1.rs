// コンパイル時に、Rust は型がどれだけの領域を使うかを知る必要があります。
// これは再帰的な型、つまり値が自分自身の一部として
// 同じ型の別の値を持てる型では問題になります。この問題を回避するには、
// データをヒープに保存するスマートポインタ `Box` を使います。
// これで再帰的な型を包むことができます。
//
// この問題で実装する再帰的な型は「cons リスト」で、
// 関数型プログラミング言語でよく見られるデータ構造です。cons リストの
// 各項目は、現在の項目の値と、次の項目という
// 2つの要素を持ちます。最後の項目は `Nil` という値です。

// TODO: コードがコンパイルできるように、enum の定義で `Box` を使ってください。
#[derive(PartialEq, Debug)]
enum List {
    Cons(i32, List),
    Nil,
}

// TODO: 空の cons リストを作ってください。
fn create_empty_list() -> List {
    todo!()
}

// TODO: 空でない cons リストを作ってください。
fn create_non_empty_list() -> List {
    todo!()
}

fn main() {
    println!("This is an empty cons list: {:?}", create_empty_list());
    println!(
        "This is a non-empty cons list: {:?}",
        create_non_empty_list(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_empty_list() {
        assert_eq!(create_empty_list(), List::Nil);
    }

    #[test]
    fn test_create_non_empty_list() {
        assert_ne!(create_empty_list(), create_non_empty_list());
    }
}
