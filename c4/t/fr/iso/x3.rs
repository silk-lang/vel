fn f<I: IntoIterator>(i: I) -> I::IntoIter { i.into_iter() } fn main() { let mut it = f(0..5u8); println!("{}", it.next().unwrap() * 2); }
