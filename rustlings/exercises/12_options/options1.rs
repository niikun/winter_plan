// この関数は、冷蔵庫にアイスクリームがどれだけ残っているかを返します。
// 22:00（24時間制）より前なら、5 スクープ残っています。22:00 になると
// 誰かが全部食べてしまうので、アイスクリームは残りません（値は 0）。
// `hour_of_day` が 23 より大きい場合は `None` を返してください。
fn maybe_ice_cream(hour_of_day: u16) -> Option<u16> {
    // TODO: 関数の本体を完成させてください。
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_value() {
        // TODO: このテストを直してください。Option に含まれている値を
        // どうやって取り出しますか？
        let ice_creams = maybe_ice_cream(12);

        assert_eq!(ice_creams, 5); // この行は変更しないこと。
    }

    #[test]
    fn check_ice_cream() {
        assert_eq!(maybe_ice_cream(0), Some(5));
        assert_eq!(maybe_ice_cream(9), Some(5));
        assert_eq!(maybe_ice_cream(18), Some(5));
        assert_eq!(maybe_ice_cream(22), Some(0));
        assert_eq!(maybe_ice_cream(23), Some(0));
        assert_eq!(maybe_ice_cream(24), None);
        assert_eq!(maybe_ice_cream(25), None);
    }
}
