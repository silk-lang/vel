mod m { pub struct W { pub inner: Vec<i32>, len: usize } pub fn mk() -> W { W { inner: vec![1], len: 1 } } } fn main() { let w = m::mk(); println!("{}", w.inner.len()); }
