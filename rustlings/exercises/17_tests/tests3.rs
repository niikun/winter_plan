struct Rectangle {
    width: i32,
    height: i32,
}

impl Rectangle {
    // この関数は変更しないこと。
    fn new(width: i32, height: i32) -> Self {
        if width <= 0 || height <= 0 {
            // ここでは `Result` を返すほうが望ましいですが、
            // パニックする可能性のある関数のテスト方法を学びたいので、このようにしています。
            panic!("Rectangle width and height must be positive");
        }

        Rectangle { width, height }
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_width_and_height() {
        // TODO: このテストは、長方形のサイズが、コンストラクタに渡した
        // サイズになっているかを確認するようにしてください。
        let rect = Rectangle::new(10, 20);
        assert_eq!(todo!(), 10); // 幅を確認
        assert_eq!(todo!(), 20); // 高さを確認
    }

    // TODO: このテストは、幅が負の長方形を作ろうとしたときに、
    // プログラムがパニックするかを確認するようにしてください。
    #[test]
    fn negative_width() {
        let _rect = Rectangle::new(-10, 10);
    }

    // TODO: このテストは、幅が負の長方形を作ろうとしたときに、
    // 高さが負の長方形を作ろうとしたときに、プログラムがパニックするかを確認するようにしてください。
    #[test]
    fn negative_height() {
        let _rect = Rectangle::new(10, -10);
    }
}
