use std::fmt::Debug;
fn mk<T: Default + Debug>() -> impl Fn() { || println!("{:?}", T::default()) }
fn call(f: &dyn Fn()) { f() }
fn main() {
    let a = mk::<u32>();
    let b = mk::<String>();
    call(&b);
    call(&a);
}
