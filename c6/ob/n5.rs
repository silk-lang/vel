struct S<'a,'b>{x:&'a str, y:&'b str}
fn h<'a,'b>(out: &mut S<'a,'b>, s: &'b str) { out.y = s; let _ = out.x; }
fn main() {}
