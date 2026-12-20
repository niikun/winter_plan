// この問題では、`Rc<T>` 型で複数の所有者という概念を表現します。
// これは太陽系のモデルで、`Sun` 型と複数の `Planet` があります。
// 惑星は太陽の所有権を持ち、太陽の周りを
// 公転していることを表します。

use std::rc::Rc;

#[derive(Debug)]
struct Sun;

#[derive(Debug)]
enum Planet {
    Mercury(Rc<Sun>),
    Venus(Rc<Sun>),
    Earth(Rc<Sun>),
    Mars(Rc<Sun>),
    Jupiter(Rc<Sun>),
    Saturn(Rc<Sun>),
    Uranus(Rc<Sun>),
    Neptune(Rc<Sun>),
}

impl Planet {
    fn details(&self) {
        println!("Hi from {self:?}!");
    }
}

fn main() {
    // ここで自由に試してみても構いません。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc1() {
        let sun = Rc::new(Sun);
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 1 個

        let mercury = Planet::Mercury(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 2 個
        mercury.details();

        let venus = Planet::Venus(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 3 個
        venus.details();

        let earth = Planet::Earth(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 4 個
        earth.details();

        let mars = Planet::Mars(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 5 個
        mars.details();

        let jupiter = Planet::Jupiter(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 6 個
        jupiter.details();

        // TODO
        let saturn = Planet::Saturn(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 7 個
        saturn.details();

        // TODO
        let uranus = Planet::Uranus(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 8 個
        uranus.details();

        // TODO
        let neptune = Planet::Neptune(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 9 個
        neptune.details();

        assert_eq!(Rc::strong_count(&sun), 9);

        drop(neptune);
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 8 個

        drop(uranus);
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 7 個

        drop(saturn);
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 6 個

        drop(jupiter);
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 5 個

        drop(mars);
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 4 個

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 3 個

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 2 個

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 参照 1 個

        assert_eq!(Rc::strong_count(&sun), 1);
    }
}
