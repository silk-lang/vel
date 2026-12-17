// Assignments that must NOT drop: MaybeUninit, ManuallyDrop, union fields, through references.
use std::mem::{ManuallyDrop, MaybeUninit};
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
union U { a: ManuallyDrop<E>, b: u32 }
fn set_mu(m: &mut MaybeUninit<E>, v: u8) { *m = MaybeUninit::new(E(v)); }
fn set_md(m: &mut ManuallyDrop<E>, v: u8) { *m = ManuallyDrop::new(E(v)); }
#[allow(unused_unsafe)]
fn set_u(u: &mut U) { unsafe { u.a = ManuallyDrop::new(E(5)); } }
fn main() {
    let mut m = MaybeUninit::<E>::uninit();
    set_mu(&mut m, 1);
    set_mu(&mut m, 2);
    let e = unsafe { m.assume_init() };
    println!("mu {}", e.0);
    let mut md = ManuallyDrop::new(E(3));
    set_md(&mut md, 4);
    println!("md {}", md.0);
    let mut u = U { b: 7 };
    set_u(&mut u);
    unsafe { println!("u {}", u.a.0); ManuallyDrop::drop(&mut u.a); }
    let mut arr: [MaybeUninit<E>; 2] = [MaybeUninit::uninit(), MaybeUninit::uninit()];
    arr[0] = MaybeUninit::new(E(8));
    arr[1].write(E(9));
    let p = arr.as_mut_ptr();
    unsafe { *p = MaybeUninit::new(E(10)); }
    unsafe { drop(arr[1].assume_read()); }
    println!("end");
}
trait AssumeRead<T> { unsafe fn assume_read(&self) -> T; }
impl<T> AssumeRead<T> for MaybeUninit<T> { unsafe fn assume_read(&self) -> T { self.as_ptr().read() } }
