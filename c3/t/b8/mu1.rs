use std::mem::MaybeUninit;
static mut S: MaybeUninit<[u8; 8]> = MaybeUninit::uninit();
const K: MaybeUninit<u64> = MaybeUninit::uninit();
struct H { a: u32, b: MaybeUninit<u32> }
static H1: H = H { a: 5, b: MaybeUninit::uninit() };
const ARR: [MaybeUninit<u16>; 3] = [const { MaybeUninit::uninit() }; 3];
const fn mk() -> u32 { let mut m = MaybeUninit::<u32>::uninit(); m.write(11); unsafe { m.assume_init() } }
const fn mk2() -> u64 { let mut a = [MaybeUninit::<u64>::uninit(); 2]; a[1].write(3); a[0] = MaybeUninit::new(4); unsafe { a[0].assume_init() + a[1].assume_init() } }
const fn mk3() -> u8 { let mut m = MaybeUninit::<(u8, u8)>::uninit(); unsafe { let p = m.as_mut_ptr(); (*p).0 = 1; (*p).1 = 2; let v = m.assume_init(); v.0 + v.1 } }
const M: u32 = mk(); const M2: u64 = mk2(); const M3: u8 = mk3();
fn main() {
    unsafe { (*(&raw mut S)).as_mut_ptr().write([1; 8]); println!("{:?}", (*(&raw const S)).assume_init_ref()); }
    let mut k = K; k.write(9); println!("{}", unsafe { k.assume_init() });
    println!("{}", H1.a);
    let mut a = ARR; a[2].write(7); println!("{}", unsafe { a[2].assume_init() });
    println!("{} {} {}", M, M2, M3);
}
