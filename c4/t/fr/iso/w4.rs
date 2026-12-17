struct S; impl S { fn tk<U: IntoIterator>(self, u: U) -> U::IntoIter { u.into_iter() } } fn main() { let mut z = S.tk(5..10); println!("{}", z.next().unwrap() * 2); }
