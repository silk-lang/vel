use std::fmt::Debug;
fn cap<T: Debug + Clone>(t: T) -> impl Fn() -> String + Clone { move || format!("{:?}", t.clone()) }
fn main() {
    let a = cap(5u8);
    let b = a.clone();
    println!("{}", b());
}
