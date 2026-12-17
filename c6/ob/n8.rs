fn h<'a,'b>(out: &mut &'a str, s: &'b str) where 'b: 'a { *out = s; }
fn main() {}
