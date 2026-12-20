# ベクター

ベクターは、Rust で最もよく使われるデータ構造の1つです。他のプログラミング言語では
単に配列と呼ばれるものですが、Rust はやや低いレベルで動作するため、Rust の配列は
スタックに保存され（つまり伸び縮みできず、サイズがコンパイル時に分かっている必要があります）、
ベクターはヒープに保存されます（こうした制約はありません）。

ベクターは本ではやや後ろの章に出てきますが、早めに触れておく価値が
あると考えています。もう1つの便利なデータ構造であるハッシュマップは、後で扱います。

## 参考資料

- [Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [`iter_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.iter_mut)
- [`map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map)
