// TODO: この関数のコンパイルエラーを直してください。
fn picky_eater(food: &str) -> &str {
    if food == "strawberry" {
        "Yummy!"
    } else if food == "potato" {
        "I guess I can eat that."
    } else {
        "No thanks!"
    } 
}

fn main() {
    // ここで自由に試してみても構いません。
}

// TODO: テストを読んで、期待される動作を理解してください。
// テストは変更せずに、すべてのテストを通してください。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yummy_food() {
        // つまり、`picky_eater` を引数 "strawberry" で呼ぶと "Yummy!" を返すべき、ということです。
        assert_eq!(picky_eater("strawberry"), "Yummy!");
    }

    #[test]
    fn neutral_food() {
        assert_eq!(picky_eater("potato"), "I guess I can eat that.");
    }

    #[test]
    fn default_disliked_food() {
        assert_eq!(picky_eater("broccoli"), "No thanks!");
        assert_eq!(picky_eater("gummy bears"), "No thanks!");
        assert_eq!(picky_eater("literally anything"), "No thanks!");
    }
}
