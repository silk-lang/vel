struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
#[inline(never)]
fn neg(a: i8) -> i8 { let _g = E(16); -a }
#[inline(never)]
fn neg2(a: i8) -> i8 { let _g = E(17); let r = -a; r }
fn main() {
    let z = std::hint::black_box(0);
    let r = std::panic::catch_unwind(|| neg(-128 + z as i8)); println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| neg2(-128 + z as i8)); println!("{}", r.is_err());
}
