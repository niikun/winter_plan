// この問題では、スマートポインタ `Cow`（Clone-On-Write）を扱います。借用したデータを
// 包んで不変のアクセスを提供し、変更や所有権が必要になったときに
// 初めてデータをクローンします。この型は、`Borrow` トレイトを通じて
// 一般的な借用データと連携するよう設計されています。

use std::borrow::Cow;

fn abs_all(input: &mut Cow<[i32]>) {
    for ind in 0..input.len() {
        let value = input[ind];
        if value < 0 {
            // すでに所有していなければ、ベクターにクローンする。
            input.to_mut()[ind] = -value;
        }
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_mutation() {
        // `input` を変更する必要があるので、クローンが発生する。
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        assert!(matches!(input, Cow::Owned(_)));
    }

    #[test]
    fn reference_no_mutation() {
        // `input` を変更する必要がないので、クローンは発生しない。
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        // TODO: `todo!()` を `Cow::Owned(_)` か `Cow::Borrowed(_)` に置き換えてください。
        assert!(matches!(input, todo!()));
    }

    #[test]
    fn owned_no_mutation() {
        // `&` なしで `vec` を渡して、`Cow` に直接所有させることもできます。この
        // 場合、変更は発生せず（すべての数がすでに絶対値）、
        // クローンも発生しません。ただし、借用も変更もされなかったので、
        // 結果は所有されたままです。
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: `todo!()` を `Cow::Owned(_)` か `Cow::Borrowed(_)` に置き換えてください。
        assert!(matches!(input, todo!()));
    }

    #[test]
    fn owned_mutation() {
        // もちろん、変更が発生する場合（すべての数が絶対値ではない場合）も
        // 同じです。この場合、`abs_all` 関数内の `to_mut()` の呼び出しは、
        // 以前と同じデータへの参照を返します。
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: `todo!()` を `Cow::Owned(_)` か `Cow::Borrowed(_)` に置き換えてください。
        assert!(matches!(input, todo!()));
    }
}
