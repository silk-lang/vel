fn f<I: IntoIterator>(i: I) -> I::IntoIter { i.into_iter() } fn main() { let mut it = f(0..5); println!("{}", it.next().unwrap() * 2); }
