fn run<F: FnOnce() -> R, R>(f: F) -> Result<R, Option<Box<dyn std::any::Any + Send + 'static>>> { Ok(f()) }
fn set_via(r: &mut u8) { *r = 9; }
fn main() {
    let mut z = 4u8;
    let r2 = run(|| { set_via(&mut z); });
    set_via(&mut z);
    println!("{}", r2.is_err());
}
