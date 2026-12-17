fn f() -> impl Iterator<Item = u32> { vec![1i64].into_iter() } fn main() { for x in f() { println!("{}", x); } }
