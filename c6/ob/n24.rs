fn h<'a,'b,'c>(out: &mut &'a str, s: &'c str) where 'c: 'b, 'b: 'a { *out = s; }
fn main() {}
