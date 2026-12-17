// Captures plus generics; Copy/Clone and Send of a generic closure whose parent type is not Copy.
use std::fmt::Debug;
fn cap<T: Debug + Clone>(t: T) -> impl Fn() -> String + Clone { move || format!("{:?}", t.clone()) }
fn nocap<T: Default + Debug>() -> impl Fn() -> String + Copy { || format!("{:?}", T::default()) }
fn send<T>() -> impl Fn() + Send { || { let _ = std::mem::size_of::<T>(); } }
struct NotCopy(#[allow(dead_code)] Vec<u8>);
impl Default for NotCopy { fn default() -> Self { NotCopy(vec![1]) } }
impl Debug for NotCopy { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "NC") } }
fn needs_copy<F: Copy + Fn() -> String>(f: F) -> String { let g = f; f() + &g() }
fn main() {
    let a = cap(5u8); let b = cap(6u8);
    println!("{} {}", a(), b());
    let c = cap(String::from("s")); println!("{}", c());
    println!("{}", needs_copy(nocap::<NotCopy>()));
    println!("{}", needs_copy(nocap::<u32>()));
    let s = send::<std::rc::Rc<u8>>(); s();
    let h = std::thread::spawn(s); h.join().unwrap();
    println!("ok");
}
