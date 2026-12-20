// `use` キーワードを使うと、どこからでも（特に標準ライブラリから）
// モジュールのパスをスコープに持ち込めます。

// TODO: `std::time` モジュールの `SystemTime` と `UNIX_EPOCH` を
// スコープに持ち込んでください。1行で書けたらスタイル点のボーナスです！
// use ???;

fn main() {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(n) => println!("1970-01-01 00:00:00 UTC was {} seconds ago!", n.as_secs()),
        Err(_) => panic!("SystemTime before UNIX EPOCH!"),
    }
}
