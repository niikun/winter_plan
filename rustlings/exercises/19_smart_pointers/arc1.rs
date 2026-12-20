// この問題では、0 から 99 までの値を持つ `u32` の `Vec`、`numbers` が
// 与えられています。この数の集まりを、8 つの異なるスレッドで
// 同時に使いたいと思います。各スレッドは、オフセットを付けて
// 8 つおきの値の合計を求めます。
//
// 最初のスレッド（オフセット 0）は、0, 8, 16, … を合計します。
// 2番目のスレッド（オフセット 1）は、1, 9, 17, … を合計します。
// 3番目のスレッド（オフセット 2）は、2, 10, 18, … を合計します。
// …
// 8番目のスレッド（オフセット 7）は、7, 15, 23, … を合計します。
//
// 各スレッドは、数のベクターへの参照カウント方式のポインタを
// 所有する必要があります。しかし `Rc` はスレッドセーフではありません。そのため `Arc` を使う必要があります。
//
// スレッドの生成と join の仕方には気を取られないでください。それは
// 後のスレッドの問題で練習します。

// 下の行は変更しないこと。
#![forbid(unused_imports)]
use std::{sync::Arc, thread};

fn main() {
    let numbers: Vec<_> = (0..100u32).collect();

    // TODO: `Arc` を使って `shared_numbers` を定義してください。
    // let shared_numbers = ???;

    let mut join_handles = Vec::new();

    for offset in 0..8 {
        // TODO: `shared_numbers` を使って `child_numbers` を定義してください。
        // let child_numbers = ???;

        let handle = thread::spawn(move || {
            let sum: u32 = child_numbers.iter().filter(|&&n| n % 8 == offset).sum();
            println!("Sum of offset {offset} is {sum}");
        });

        join_handles.push(handle);
    }

    for handle in join_handles.into_iter() {
        handle.join().unwrap();
    }
}
