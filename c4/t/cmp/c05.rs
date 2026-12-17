fn f<T: PartialEq>(a: T, b: T) -> bool { a == b } fn main() { println!("{}", f(Some(1), Some(1))); }
