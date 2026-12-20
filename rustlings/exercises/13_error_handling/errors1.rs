// TODO: この関数は、空の文字列を渡されると、名札に印刷するテキストを
// 生成しません。単に `None` を返すのではなく、何が問題だったのかを
// 説明してくれるほうが親切です。ありがたいことに Rust には、
// エラー状態を表せる `Option` に似た仕組みがあります。
// 関数のシグネチャと本体を変更して、`Option<String>` の代わりに
// `Result<String, String>` を返すようにしてください。
fn generate_nametag_text(name: String) -> Option<String> {
    if name.is_empty() {
        // 空の名前は許可されない
        None
    } else {
        Some(format!("Hi! My name is {name}"))
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_nametag_text_for_a_nonempty_name() {
        assert_eq!(
            generate_nametag_text("Beyoncé".to_string()).as_deref(),
            Ok("Hi! My name is Beyoncé"),
        );
    }

    #[test]
    fn explains_why_generating_nametag_text_fails() {
        assert_eq!(
            generate_nametag_text(String::new())
                .as_ref()
                .map_err(|e| e.as_str()),
            Err("Empty names aren't allowed"),
        );
    }
}
