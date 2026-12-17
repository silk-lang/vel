use std::borrow::Cow;
#[derive(PartialEq, PartialOrd, Debug)] struct P(i32);
fn gt<T: PartialOrd>(a: &T, b: &T) -> bool { a > b }
fn main() {
    let s = String::from("b");
    println!("{} {} {}", s == "b", s.as_str() < "c", &s[..] >= "a");
    println!("{} {}", s == *"b", "b" == s);
    println!("{} {}", Cow::Borrowed("b") == s, s == Cow::<str>::Owned("b".into()));
    println!("{} {} {}", [1, 2, 3] < [1, 3, 0], [1, 2] == [1, 2], vec![1, 2] == [1, 2]);
    println!("{} {}", &&1 < &&2, &1 == &1);
    println!("{} {}", P(1) < P(2), Some(P(3)) > None);
    println!("{} {}", gt(&2.5, &1.0), gt(&"x", &"y"));
    println!("{} {}", (1, "a") < (1, "b"), 'a' <= 'a');
    let v = vec![String::from("x")];
    println!("{}", v.iter().any(|x| x == "x"));
    println!("{}", v[0] > String::from("w"));
    let r: &[i32] = &[1, 2];
    println!("{} {}", r == [1, 2], r < &[1, 3][..]);
}
