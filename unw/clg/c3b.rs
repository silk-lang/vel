fn send<T>() -> impl Fn() + Send { || { let _ = std::mem::size_of::<T>(); } }
fn main() {
    let s = send::<std::rc::Rc<u8>>(); s();
    let h = std::thread::spawn(s); h.join().unwrap();
    println!("ok");
}
