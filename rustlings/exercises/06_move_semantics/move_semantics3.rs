// TODO: 新しい行を追加せずに、関数のコンパイルエラーを直してください。
fn fill_vec(vec: &mut Vec<i32>) -> Vec<i32> {
    vec.push(88);

    vec.clone()
}

fn main() {
    let mut vec0 = vec![22, 44, 66];
    let vec1 = fill_vec(&mut vec0);
    assert_eq!(vec1, [22, 44, 66, 88]);
    assert_eq!(vec0, [22, 44, 66, 88]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_semantics3() {
        let mut vec0 = vec![22, 44, 66];
        let vec1 = fill_vec(&mut vec0);
        assert_eq!(vec1, [22, 44, 66, 88]);
    }
}
