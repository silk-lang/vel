fn f<'a,'b>(s: &'b &'a str) -> &'a str { *s }
fn main() {}
