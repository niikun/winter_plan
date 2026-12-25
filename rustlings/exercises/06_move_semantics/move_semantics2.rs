fn fill_vec(vec: &Vec<i32>) -> Vec<i32> {
    let mut vec = vec.clone();

    vec.push(88);

    vec
}

fn main() {
    // ここで自由に試してみても構いません。
    let mut vec0 = vec![22,44];
    println!("{:?}",fill_vec(&vec0))
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: テストのコンパイルエラーを直すために、`vec0` と `vec1` の
    // 両方のベクターを同時に使えるようにしてください。
    #[test]
    fn move_semantics2() {
        let vec0 = vec![22, 44, 66];

        let vec1 = fill_vec(&vec0);

        assert_eq!(vec0, [22, 44, 66]);
        assert_eq!(vec1, [22, 44, 66, 88]);
    }
}
