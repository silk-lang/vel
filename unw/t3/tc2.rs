use std::panic::Location;
trait T { #[track_caller] fn m(&self) -> &'static Location<'static>; #[track_caller] fn d(&self) -> &'static Location<'static> { Location::caller() } }
struct S;
impl T for S { fn m(&self) -> &'static Location<'static> { Location::caller() } }
trait U { fn u(&self) -> &'static Location<'static>; }
impl U for S { #[track_caller] fn u(&self) -> &'static Location<'static> { Location::caller() } }
fn main() {
    println!("{}", S.m());
    println!("{}", S.d());
    let d: &dyn T = &S;
    println!("dyn m {}", d.m());
    println!("dyn d {}", d.d());
    println!("u {}", S.u());
    let du: &dyn U = &S;
    println!("dyn u {}", du.u());
}
