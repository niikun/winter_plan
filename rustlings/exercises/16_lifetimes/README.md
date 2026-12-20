# ライフタイム

ライフタイムは、参照が、ある状況で有効であるのに十分な長さ生きるかどうかを
どう検査するかを、コンパイラに伝えます。たとえばライフタイムは、
「戻り値が有効になるよう、引数 'a が引数 'b と同じ長さ生きることを保証せよ」
といったことを表します。

ライフタイムが必要なのは借用、つまり参照だけです。コピーされた引数やムーブされた引数は
そのスコープ内で所有されており、外側から参照されることはないからです。
ライフタイムのおかげで、たとえば関数の呼び出し側のコードが、引数が有効であることを
検査できます。ライフタイムは、呼び出し側に制約を課します。

ライフタイム注釈についてもっと学びたい方は、[lifetimekata](https://tfpk.github.io/lifetimekata/) プロジェクトがあります。
Rustlings に似た形式の問題集で、ライフタイム注釈の書き方を
学ぶことに特化しています。

## 参考資料

- [Lifetimes (in Rust By Example)](https://doc.rust-lang.org/stable/rust-by-example/scope/lifetime.html)
- [Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
