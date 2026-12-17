struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn run(f: Box<dyn FnOnce(u8) -> u64>) -> u64 { f(3) }
fn main() {
    // large aggregate FnOnce env
    let big = [7u64; 8]; let d = D("big");
    println!("{}", run(Box::new(move |x| { let d2 = d; let _ = d2.0; big.iter().sum::<u64>() + x as u64 })));
    // ZST FnOnce env with args
    println!("{}", run(Box::new(|x| x as u64 * 2)));
    // single scalar FnOnce env
    let s = String::from("abc");
    println!("{}", run(Box::new(move |x| { let t = s; t.len() as u64 + x as u64 })));
    // Fn closure with scalar env
    let v = vec![1u64, 2];
    println!("{}", run(Box::new(move |x| v.iter().sum::<u64>() + x as u64)));
    // thread::spawn path
    let e = D("thr");
    std::thread::spawn(move || { let _ = &e; println!("in thread"); }).join().unwrap();
    // generic: FnOnce boxed from generic fn
    fn boxit<F: FnOnce(u8) -> u64 + 'static>(f: F) -> Box<dyn FnOnce(u8) -> u64> { Box::new(f) }
    let g = D("gen");
    println!("{}", run(boxit(move |x| { let _ = &g; x as u64 })));
    println!("end");
}
