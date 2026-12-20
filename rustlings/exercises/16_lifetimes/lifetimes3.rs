// 構造体が参照を持つ場合にも、ライフタイムが必要です。

// TODO: 構造体に関するコンパイルエラーを直してください。
struct Book {
    author: &str,
    title: &str,
}

fn main() {
    let book = Book {
        author: "George Orwell",
        title: "1984",
    };

    println!("{} by {}", book.title, book.author);
}
