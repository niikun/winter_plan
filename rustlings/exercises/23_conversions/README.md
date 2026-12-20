# 型変換

Rust には、ある型の値を別の型に変換する方法がたくさんあります。

最も単純な型変換は、型キャスト式です。二項演算子 `as` で表します。たとえば `println!("{}", 1 + 1.0);` は、`1` が整数で `1.0` が浮動小数点数なのでコンパイルできません。しかし `println!("{}", 1 as f32 + 1.0)` ならコンパイルできます。問題 [`using_as`](using_as.rs) で、これを扱います。

Rust には、実装することで型変換をしやすくするトレイトもあります。これらのトレイトは [`convert`](https://doc.rust-lang.org/std/convert/index.html) モジュールにあります。
トレイトは次のとおりです:

- `From` と `Into`: [`from_into`](from_into.rs) で扱います
- `TryFrom` と `TryInto`: [`try_from_into`](try_from_into.rs) で扱います
- `AsRef` と `AsMut`: [`as_ref_mut`](as_ref_mut.rs) で扱います

さらに、`std::str` モジュールには [`FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html) というトレイトがあり、文字列の `parse` メソッドを通じて、文字列を目的の型に変換するのに役立ちます。ある型 `Person` に対して正しく実装すれば、`let p: Person = "Mark,20".parse().unwrap()` は、コンパイルでき、パニックせずに実行できるはずです。

これらが、***標準ライブラリの範囲で***データを目的の型に変換する主な方法です。

## 参考資料

これらは本では直接扱われていませんが、標準ライブラリには優れたドキュメントがあります。

- [conversions](https://doc.rust-lang.org/std/convert/index.html)
- [`FromStr` trait](https://doc.rust-lang.org/std/str/trait.FromStr.html)
