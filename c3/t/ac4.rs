struct S<T>(T);
impl<T> S<T> { const D: usize = std::mem::size_of::<T>(); }
fn main() { let x = 4usize; match x { S::<u32>::D => println!("four"), _ => println!("other") } }
