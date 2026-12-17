use std::panic;
fn set_via(r: &mut u8) { *r = 9; }
fn main() {
    let mut z = 4u8;
    let r2 = panic::catch_unwind(panic::AssertUnwindSafe(|| { set_via(&mut z); }));
    set_via(&mut z);
    println!("{}", r2.is_err());
}
