fn g<T>() -> &'static Option<T> { &None }
fn main() { println!("{}", g::<String>().is_none()); }
