#[derive(Debug, Clone, Copy)] struct P { x: i32, y: i32 }
trait T { const O: P = P { x: 1, y: -2 }; const A: (u8, bool) = (7, true); }
struct X; struct Y;
impl T for X {}
impl T for Y { const O: P = P { x: 3, y: 4 }; }
fn g<U: T>() -> P { U::O }
fn main() { println!("{:?} {:?} {:?} {:?} {:?}", X::O, Y::O, g::<X>(), g::<Y>(), X::A); let r = &X::O; println!("{}", r.x + Y::O.y); }
