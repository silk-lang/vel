struct P<'a, 'b: 'a> { x: &'a str, y: &'b str }
fn h<'a,'b>(p: P<'a,'b>, out: &mut &'a str, s: &'b str) { let _ = (p.x, p.y); *out = s; }
fn main() {}
