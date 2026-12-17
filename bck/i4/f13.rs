fn f() -> &'static Option<String> { &Some(String::new()) }
fn main() { println!("{:?}", f()); }
