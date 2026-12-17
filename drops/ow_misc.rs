// Overwrites through raw pointers, slices, statics, trait objects, generics, ManuallyDrop, MaybeUninit, Cell/RefCell.
use std::cell::{Cell, RefCell};
use std::mem::{ManuallyDrop, MaybeUninit};
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
fn set<T>(slot: &mut T, v: T) { *slot = v; println!("generic set"); }
unsafe fn raw_set<T>(p: *mut T, v: T) { *p = v; }
fn main() {
    let mut e = E(1);
    set(&mut e, E(2));
    let mut z = Z;
    set(&mut z, Z);
    let mut o: Option<E> = Some(E(3));
    set(&mut o, None);
    unsafe { raw_set(&mut e, E(4)); }
    unsafe { raw_set(&mut z as *mut Z, Z); }
    println!("-- raw write (no drop)");
    unsafe { std::ptr::write(&mut e, E(5)); }
    let mut mu = MaybeUninit::<E>::uninit();
    mu.write(E(6));
    let got = unsafe { mu.assume_init() };
    println!("got {}", got.0);
    let mut md = ManuallyDrop::new(E(7));
    *md = E(8);
    println!("md {}", md.0);
    unsafe { ManuallyDrop::drop(&mut md); }
    println!("-- cells");
    let c = Cell::new(Some(E(10)));
    c.set(Some(E(11)));
    c.set(None);
    let rc = RefCell::new(E(12));
    *rc.borrow_mut() = E(13);
    rc.replace(E(14));
    println!("-- slices");
    let mut arr = [E(20), E(21), E(22)];
    let s: &mut [E] = &mut arr[1..];
    s[0] = E(23);
    if let Some(last) = s.last_mut() { *last = E(24); }
    s.swap(0, 1);
    println!("-- dyn");
    let mut b: Box<dyn std::any::Any> = Box::new(E(30));
    let bz: Box<dyn std::any::Any> = Box::new(Z); b = bz;
    b = Box::new(E(31));
    println!("end {}", e.0);
    drop(b);
}
