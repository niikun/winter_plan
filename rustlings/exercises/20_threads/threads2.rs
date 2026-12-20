// 前の問題の続きで、すべてのスレッドに作業を完了させたいと思います。
// ただし今回は、生成したスレッドが共有された値
// `JobStatus.jobs_done` を更新する役割を担います。

use std::{sync::Arc, thread, time::Duration};

struct JobStatus {
    jobs_done: u32,
}

fn main() {
    // TODO: **可変な**共有状態が欲しい場合、`Arc` だけでは足りません。
    let status = Arc::new(JobStatus { jobs_done: 0 });

    let mut handles = Vec::new();
    for _ in 0..10 {
        let status_shared = Arc::clone(&status);
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(250));

            // TODO: 共有された値を更新する前に、何らかの操作が必要です。
            status_shared.jobs_done += 1;
        });
        handles.push(handle);
    }

    // すべてのジョブが完了するのを待つ。
    for handle in handles {
        handle.join().unwrap();
    }

    // TODO: `JobStatus.jobs_done` の値を表示してください。
    println!("Jobs done: {}", todo!());
}
