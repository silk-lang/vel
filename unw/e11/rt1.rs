struct S { v: Vec<u8>, n: u32 }
impl S { fn total(&self) -> u32 { self.v.iter().map(|&x| x as u32).sum::<u32>() + self.n } }
fn mk(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || v.len() + v[0] as usize }
fn mk2(s: &S) -> impl Fn() -> u32 + '_ { || s.total() + s.v.len() as u32 }
fn main() {
    let v = vec![5u8, 6];
    println!("{}", mk(&v)());
    let s = S { v: vec![1, 2, 3], n: 10 };
    println!("{}", mk2(&s)());
    let mut w = vec![1u8];
    let r = &mut w;
    { let c = || r.len() + r[0] as usize; println!("{}", c()); }
    r.push(9);
    { let mut c = || { r.push(3); r.len() }; println!("{}", c()); }
    let rr = &&w;
    let c = || rr.len() + rr[1] as usize;
    println!("{}", c());
    let mut p = (String::from("a"), String::from("b"));
    let mut c2 = || { let l = p.0.len(); p.1.push('x'); let q = &p; l + q.1.len() };
    println!("{}", c2());
    println!("{:?}", p);
    let x = 7u32; let rx = &x;
    let c3 = || rx.count_ones() + rx.leading_zeros();
    println!("{}", c3());
    let nested = &s;
    let c4 = || { let inner = || nested.total(); inner() + nested.n };
    println!("{}", c4());
}
