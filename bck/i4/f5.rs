struct Pt(i32, i32);
fn f() -> &'static Pt { &Pt(1, 2) }
fn main() { println!("{}", f().0); }
