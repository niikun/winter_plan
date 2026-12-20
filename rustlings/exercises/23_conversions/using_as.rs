// Rust の型キャストは、`as` 演算子を使って行います。
// `as` 演算子は型キャストのときだけ使うものではないことに注意してください。
// インポートの名前変更にも使います。

fn average(values: &[f64]) -> f64 {
    let total = values.iter().sum::<f64>();
    // TODO: 割り算の前に型変換をしてください。
    total / values.len()
}

fn main() {
    let values = [3.5, 0.3, 13.0, 11.7];
    println!("{}", average(&values));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_proper_type_and_value() {
        assert_eq!(average(&[3.5, 0.3, 13.0, 11.7]), 7.125);
    }
}
