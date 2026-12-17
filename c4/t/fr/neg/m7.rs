fn f<T: std::ops::Add<Output = T>>(a: T) -> T { a + 1u8 } fn main() { println!("{}", f(1u8)); }
