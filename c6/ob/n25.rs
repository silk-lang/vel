fn h<'a,'b>(out: &mut &'a str, s: &'b str) where 'b: 'static { *out = s; }
fn main() {}
