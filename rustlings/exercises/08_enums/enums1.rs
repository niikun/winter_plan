#[derive(Debug)]
enum Message {
    // TODO: 下で使われているメッセージの種類をいくつか定義してください。
}

fn main() {
    println!("{:?}", Message::Resize);
    println!("{:?}", Message::Move);
    println!("{:?}", Message::Echo);
    println!("{:?}", Message::ChangeColor);
    println!("{:?}", Message::Quit);
}
