// この問題は `errors4` を改変したものです。`Box` や `From` トレイトなど、
// このコースの後半で扱う概念を使っています。
// 今は詳しく理解する必要はありませんが、
// 先に読んでも構いません。今のところ `Box<dyn ???>` 型は、
// 「??? を実装しているものなら何でもよい」という型だと考えてください。
//
// 簡単に言うと、Box のこの使い方は、値を所有したいけれど、
// 気にするのは、それが特定のトレイトを実装した型であることだけ、
// という場合のものです。そのために `Box` を `Box<dyn Trait>` 型で宣言します。
// `Trait` は、その文脈で使われる値に対して、
// コンパイラが探すトレイトです。この問題での文脈は、
// `Result` で返される可能性のあるエラーです。

use std::error::Error;
use std::fmt;

#[derive(PartialEq, Debug)]
enum CreationError {
    Negative,
    Zero,
}

// `CreationError` が `Error` を実装できるようにするために必要です。
impl fmt::Display for CreationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let description = match *self {
            CreationError::Negative => "number is negative",
            CreationError::Zero => "number is zero",
        };
        f.write_str(description)
    }
}

impl Error for CreationError {}

#[derive(PartialEq, Debug)]
struct PositiveNonzeroInteger(u64);

impl PositiveNonzeroInteger {
    fn new(value: i64) -> Result<PositiveNonzeroInteger, CreationError> {
        match value {
            x if x < 0 => Err(CreationError::Negative),
            0 => Err(CreationError::Zero),
            x => Ok(PositiveNonzeroInteger(x as u64)),
        }
    }
}

// TODO: 正しい戻り値の型 `Result<(), Box<dyn ???>>` を追加してください。
// 2つのエラーをまとめて表すには何を使えばよいでしょうか？ 両方が実装しているトレイトはありますか？
fn main() {
    let pretend_user_input = "42";
    let x: i64 = pretend_user_input.parse()?;
    println!("output={:?}", PositiveNonzeroInteger::new(x)?);
    Ok(())
}
