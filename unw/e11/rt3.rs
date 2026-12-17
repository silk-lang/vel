fn f(v: &mut Vec<u8>) { let mut c = || { v[0] = 9; v.push(4); v[1] += 1; }; c(); c(); }
fn g(v: &Vec<String>) -> impl Fn() -> usize + '_ { move || v.len() + v[0].len() }
fn h(v: &Vec<u8>) -> impl Fn() -> u8 + '_ { || { let inner = || v[0] + v.iter().sum::<u8>(); inner() } }
struct P { a: Vec<u8>, b: String }
fn k(p: &mut P) { let mut c = || { p.a.push(1); p.b.push_str(&p.a.len().to_string()); }; c(); c(); }
fn main() {
    let mut v = vec![1u8, 2]; f(&mut v); println!("{:?}", v);
    let s = vec![String::from("ab")]; println!("{}", g(&s)());
    println!("{}", h(&vec![3, 4])());
    let mut p = P { a: vec![], b: String::new() }; k(&mut p); println!("{:?} {}", p.a, p.b);
    let w = vec![10u8, 20]; let r = &w; let rr = &r;
    let c = || rr.len() + rr[1] as usize + r.first().copied().unwrap() as usize;
    println!("{}", c());
    let mut o: Option<Vec<u8>> = Some(vec![1]); let ro = &mut o;
    let mut c2 = || { if let Some(x) = ro.as_mut() { x.push(2); } ro.is_some() };
    println!("{} {:?}", c2(), o);
    let t = (vec![1u8], 5u8); let rt = &t;
    let c3 = || rt.0.len() + rt.1 as usize + rt.0[0] as usize;
    println!("{}", c3());
    let bx: Box<Vec<u8>> = Box::new(vec![7]); let rb = &bx;
    let c4 = || rb.len() + rb[0] as usize; println!("{}", c4());
    let fut = async { r.len() };
    let _ = fut;
}
