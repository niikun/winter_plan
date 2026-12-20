// `From` トレイトは、値から値への変換に使われます。`From` を
// 実装すると、`Into` の実装が自動的に提供されます。
// 詳しくはドキュメントを読んでください:
// https://doc.rust-lang.org/std/convert/trait.From.html

#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

// 渡された文字列を `Person` オブジェクトに変換できないときの
// フォールバックとして使うために、Default トレイトを実装しています。
impl Default for Person {
    fn default() -> Self {
        Self {
            name: String::from("John"),
            age: 30,
        }
    }
}

// TODO: この `From` の実装を完成させて、"Mark,20" のような形式の
// 文字列から `Person` をパースできるようにしてください。
// 年齢の部分は、`"4".parse::<u8>()` のようなやり方で
// `u8` にパースする必要があることに注意してください。
//
// 手順:
// 1. 与えられた文字列を、含まれているカンマで分割する。
// 2. 分割した結果の要素が 2 個より少ない、または多い場合は、
//    `Person` のデフォルトを返す。
// 3. 分割した結果の最初の要素を名前として使う。
// 4. 名前が空の場合は、`Person` のデフォルトを返す。
// 5. 分割した結果の2番目の要素を、年齢として `u8` にパースする。
// 6. 年齢のパースに失敗した場合は、`Person` のデフォルトを返す。
impl From<&str> for Person {
    fn from(s: &str) -> Self {}
}

fn main() {
    // `from` 関数を使う。
    let p1 = Person::from("Mark,20");
    println!("{p1:?}");

    // `Person` に `From` が実装されているので、`Into` を使える。
    let p2: Person = "Gerald,70".into();
    println!("{p2:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default() {
        let dp = Person::default();
        assert_eq!(dp.name, "John");
        assert_eq!(dp.age, 30);
    }

    #[test]
    fn test_bad_convert() {
        let p = Person::from("");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_good_convert() {
        let p = Person::from("Mark,20");
        assert_eq!(p.name, "Mark");
        assert_eq!(p.age, 20);
    }

    #[test]
    fn test_bad_age() {
        let p = Person::from("Mark,twenty");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_comma_and_age() {
        let p: Person = Person::from("Mark");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_age() {
        let p: Person = Person::from("Mark,");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name() {
        let p: Person = Person::from(",1");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name_and_age() {
        let p: Person = Person::from(",");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name_and_invalid_age() {
        let p: Person = Person::from(",one");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_trailing_comma() {
        let p: Person = Person::from("Mike,32,");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_trailing_comma_and_some_string() {
        let p: Person = Person::from("Mike,32,dog");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }
}
