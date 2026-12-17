trait T { const S: &'static str = "dflt"; }
struct X; struct Y;
impl T for X {}
impl T for Y { const S: &'static str = "over"; }
fn g<U: T>() -> &'static str { U::S }
fn main() { println!("{} {} {} {}", X::S, Y::S, g::<X>(), g::<Y>()); let a = [X::S, Y::S]; println!("{:?}", a); }
