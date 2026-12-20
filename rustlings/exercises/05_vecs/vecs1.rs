fn array_and_vec() -> ([i32; 4], Vec<i32>) {
    let a = [10, 20, 30, 40]; // 配列

    // TODO: 配列 `a` とまったく同じ要素を持つ `v` というベクターを作ってください。
    // vec! マクロを使ってください。
    // let v = ???;

    (a, v)
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array_and_vec_similarity() {
        let (a, v) = array_and_vec();
        assert_eq!(a, *v);
    }
}
