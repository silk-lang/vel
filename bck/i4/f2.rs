struct Pt { x: i32, y: i32 }
fn f() -> &'static Pt { &Pt { x: 1, y: 2 } }
fn main() { println!("{}", f().x + f().y); }
