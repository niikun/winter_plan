// これは前の `from_into` の問題に似ています。ただし今回は、
// デフォルト値にフォールバックするのではなく、`FromStr` を実装して
// エラーを返します。さらに `FromStr` を実装すると、文字列の `parse`
// メソッドで、実装した型のオブジェクトを生成できるようになります。
// 詳しくはドキュメントを読んでください:
// https://doc.rust-lang.org/std/str/trait.FromStr.html

use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Person {
    name: String,
    age: u8,
}

// `FromStr` の実装では、このエラー型を使います。
#[derive(Debug, PartialEq)]
enum ParsePersonError {
    // フィールドの数が正しくない
    BadLen,
    // 名前のフィールドが空
    NoName,
    // parse::<u8>() から包まれたエラー
    ParseInt(ParseIntError),
}

// TODO: この `FromStr` の実装を完成させて、"Mark,20" のような形式の
// 文字列から `Person` をパースできるようにしてください。
// 年齢の部分は、`"4".parse::<u8>()` のようなやり方で
// `u8` にパースする必要があることに注意してください。
//
// 手順:
// 1. 与えられた文字列を、含まれているカンマで分割する。
// 2. 分割した結果の要素が 2 個より少ない、または多い場合は、
//    `ParsePersonError::BadLen` エラーを返す。
// 3. 分割した結果の最初の要素を名前として使う。
// 4. 名前が空の場合は、`ParsePersonError::NoName` エラーを返す。
// 5. 分割した結果の2番目の要素を、年齢として `u8` にパースする。
// 6. 年齢のパースに失敗した場合は、`ParsePersonError::ParseInt` エラーを返す。
impl FromStr for Person {
    type Err = ParsePersonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {}
}

fn main() {
    let p = "Mark,20".parse::<Person>();
    println!("{p:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use ParsePersonError::*;

    #[test]
    fn empty_input() {
        assert_eq!("".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn good_input() {
        let p = "John,32".parse::<Person>();
        assert!(p.is_ok());
        let p = p.unwrap();
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 32);
    }

    #[test]
    fn missing_age() {
        assert!(matches!("John,".parse::<Person>(), Err(ParseInt(_))));
    }

    #[test]
    fn invalid_age() {
        assert!(matches!("John,twenty".parse::<Person>(), Err(ParseInt(_))));
    }

    #[test]
    fn missing_comma_and_age() {
        assert_eq!("John".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn missing_name() {
        assert_eq!(",1".parse::<Person>(), Err(NoName));
    }

    #[test]
    fn missing_name_and_age() {
        assert!(matches!(",".parse::<Person>(), Err(NoName | ParseInt(_))));
    }

    #[test]
    fn missing_name_and_invalid_age() {
        assert!(matches!(
            ",one".parse::<Person>(),
            Err(NoName | ParseInt(_)),
        ));
    }

    #[test]
    fn trailing_comma() {
        assert_eq!("John,32,".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn trailing_comma_and_some_string() {
        assert_eq!("John,32,man".parse::<Person>(), Err(BadLen));
    }
}
