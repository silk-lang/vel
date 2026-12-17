fn f<'a, 'b>(s: &'b &'a str) -> &'a str { *s }
fn g<'a, 'b>(s: &'b &'a str) -> &'b str { s }
fn main() {}
