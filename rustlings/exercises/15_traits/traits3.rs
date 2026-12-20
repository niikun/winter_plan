trait Licensed {
    // TODO: `licensing_info` にデフォルト実装を追加して、
    // 下の2つの構造体のような実装側が、関数を繰り返し書かずに
    // そのデフォルトの動作を共有できるようにしてください。
    // デフォルトのライセンス情報は、文字列 "Default license" にしてください。
    fn licensing_info(&self) -> String;
}

struct SomeSoftware {
    version_number: i32,
}

struct OtherSoftware {
    version_number: String,
}

impl Licensed for SomeSoftware {} // この行は編集しないこと。
impl Licensed for OtherSoftware {} // この行は編集しないこと。

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_licensing_info_the_same() {
        let licensing_info = "Default license";
        let some_software = SomeSoftware { version_number: 1 };
        let other_software = OtherSoftware {
            version_number: "v2.0.0".to_string(),
        };
        assert_eq!(some_software.licensing_info(), licensing_info);
        assert_eq!(other_software.licensing_info(), licensing_info);
    }
}
