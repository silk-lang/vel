trait T { const N: u32 = 5; }
struct X; struct Y;
impl T for X {}
impl T for Y { const N: u32 = 9; }
fn g<U: T>() -> u32 { U::N }
fn main() { println!("{} {} {} {}", X::N, Y::N, g::<X>(), g::<Y>()); }
