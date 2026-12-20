// このプログラムは、それぞれ最低 250ms 動く複数のスレッドを生成し、
// 各スレッドは完了までにかかった時間を返します。プログラムは、
// 生成したすべてのスレッドが終わるまで待ち、それらの戻り値を
// ベクターに集めるようにしてください。

use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    let mut handles = Vec::new();
    for i in 0..10 {
        let handle = thread::spawn(move || {
            let start = Instant::now();
            thread::sleep(Duration::from_millis(250));
            println!("Thread {i} done");
            start.elapsed().as_millis()
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        // TODO: すべてのスレッドの結果を `results` ベクターに集めてください。
        // `thread::spawn` が返す `JoinHandle` 構造体を使ってください。
    }

    if results.len() != 10 {
        panic!("Oh no! Some thread isn't done yet!");
    }

    println!();
    for (i, result) in results.into_iter().enumerate() {
        println!("Thread {i} took {result}ms");
    }
}
