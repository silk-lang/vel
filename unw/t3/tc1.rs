use std::panic::Location;
#[track_caller] fn here() -> &'static Location<'static> { Location::caller() }
#[track_caller] fn nested() -> &'static Location<'static> { here() }
trait T { #[track_caller] fn m(&self) -> &'static Location<'static>; }
struct S;
impl T for S { #[track_caller] fn m(&self) -> &'static Location<'static> { Location::caller() } }
fn main() {
    println!("{}", here());
    println!("{}", nested());
    let f: fn() -> &'static Location<'static> = here;
    println!("ptr {}", f());
    let d: &dyn T = &S;
    println!("dyn {}", d.m());
    println!("static {}", S.m());
    let c = || here();
    println!("closure {}", c());
    let g = |x: Option<i32>| x.unwrap();
    let r = std::panic::catch_unwind(|| g(None));
    let _ = r;
}
