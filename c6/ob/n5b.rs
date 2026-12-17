struct S<'a,'b>{x:&'a str, y:&'b str}
fn h<'a,'b>(out: &mut S<'a,'b>, s: &'b str) { out.x = s; let _ = out.y; }
fn main() {}
