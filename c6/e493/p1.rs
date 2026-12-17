const fn f<T>(x: Option<T>) -> Option<T> { x }
const fn g() -> usize { let x: Option<String> = None; let y: Option<Vec<u8>> = None; 3 }
const fn h(s: String) -> String { s }
const fn k<T: Copy>(x: (T, u8)) -> u8 { x.1 }
const fn m() -> Option<String> { let a: Option<String> = None; a }
const fn n(v: &Vec<u8>) -> usize { v.len() }
const C: usize = { let v: Vec<u8> = Vec::new(); let s = String::new(); std::mem::forget(v); std::mem::forget(s); 2 };
const E: Vec<u8> = Vec::new();
fn main() { println!("{:?} {} {} {} {:?} {} {} {}", f(Some(1)), g(), h("x".into()), k((1, 2)), m(), n(&vec![1]), C, E.len()); }
