#[derive(PartialEq, PartialOrd)] struct S(i32); fn main() { println!("{} {}", S(1) < S(2), &S(1) >= &S(2)); }
