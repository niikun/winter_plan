// 文字 (`char`)

fn main() {
    // _シングル_クォートに注目してください。これまで見てきた
    // ダブルクォートとは別物です。
    let my_first_initial = 'C';
    if my_first_initial.is_alphabetic() {
        println!("Alphabetical!");
    } else if my_first_initial.is_numeric() {
        println!("Numerical!");
    } else {
        println!("Neither alphabetic nor numeric!");
    }

    // TODO: 前の例と同じように、`your_character` という変数を
    // 下で宣言し、好きな文字を入れてください。
    // 英字、数字（シングルクォートで囲む）、特殊文字、母国語とは別の言語の文字、
    // 絵文字などを試してみてください 😉
    // let your_character = '';

    if your_character.is_alphabetic() {
        println!("Alphabetical!");
    } else if your_character.is_numeric() {
        println!("Numerical!");
    } else {
        println!("Neither alphabetic nor numeric!");
    }
}
