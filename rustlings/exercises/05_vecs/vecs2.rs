fn vec_loop(input: &[i32]) -> Vec<i32> {
    let mut output = Vec::new();

    for element in input {
        // TODO: `input` スライスの各要素を 2 倍して、`output` ベクターに
        // push してください。
    }

    output
}

fn vec_map_example(input: &[i32]) -> Vec<i32> {
    // map した後にベクターへ collect する例です。
    // `input` スライスの各要素を、その値に 1 を足したものに map します。
    // 入力が `[1, 2, 3]` なら、出力は `[2, 3, 4]` です。
    input.iter().map(|element| element + 1).collect()
}

fn vec_map(input: &[i32]) -> Vec<i32> {
    // TODO: ここでも `input` スライスの各要素を 2 倍したいのですが、
    // 空のベクターに手動で push するのではなく、イテレータの map を
    // 使ってください。
    // 上の関数 `vec_map_example` の例を参考にしてください。
    input
        .iter()
        .map(|element| {
            // ???
        })
        .collect()
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_loop() {
        let input = [2, 4, 6, 8, 10];
        let ans = vec_loop(&input);
        assert_eq!(ans, [4, 8, 12, 16, 20]);
    }

    #[test]
    fn test_vec_map_example() {
        let input = [1, 2, 3];
        let ans = vec_map_example(&input);
        assert_eq!(ans, [2, 3, 4]);
    }

    #[test]
    fn test_vec_map() {
        let input = [2, 4, 6, 8, 10];
        let ans = vec_map(&input);
        assert_eq!(ans, [4, 8, 12, 16, 20]);
    }
}
