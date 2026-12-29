#[derive(Debug, PartialEq)]
struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T, U> Pair<T, U> {
    fn first(&self) -> &T {
        &self.first
    }

    fn second(&self) -> &U {
        &self.second
    }
}

impl Pair<i32, bool> {
    fn special(&self) {
        println!("We are special!");
    }
}

fn main() {
    let p1 = Pair {
        first: 100,
        second: true,
    };
    assert_eq!(p1.first(), &100);
    assert_eq!(p1.second(), &true);

    let p2 = Pair {
        first: 100,
        second: true,
    };

    assert_eq!(p1, p2);

    p2.special();

    let p3 = Pair {
        first: 2.72828,
        second: false,
    };

    println!("{p3:#?}");

    //p3.special();
}
