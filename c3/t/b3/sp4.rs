fn f<T: 'static>(x: T) -> T { x }
fn g<T>(x: T) -> T where T: 'static + Copy { x }
fn main() { let s: &'static str = "a"; println!("{} {}", f(s), g(5)); let v = f(String::from("x")); let c = f(move || 3); println!("{} {}", v, c()); let h = std::thread::spawn(move || 1); println!("{}", h.join().unwrap()); }
