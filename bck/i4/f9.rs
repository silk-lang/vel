fn g<T>() -> &'static Option<T> { &None }
fn main() { let a = g::<u8>(); let b = g::<u8>(); println!("{} {}", a.is_none(), b.is_none()); }
