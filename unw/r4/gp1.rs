struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn m(v: Option<D>, k: u8) -> u8 {
    match v {
        Some(d) if k == 1 => { println!("arm1 {}", d.0); 1 }
        Some(d) if d.0.len() > 2 && k == 2 => { println!("arm2 {}", d.0); 2 }
        Some(_) => { println!("arm3"); 3 }
        None => 0,
    }
}
fn t(p: (D, D), k: u8) -> u8 {
    match p {
        (a, b) if k == 0 && a.0 == "x" => { println!("t0 {} {}", a.0, b.0); 0 }
        (a, _) if { let c = || a.0.len(); c() == 1 } => { println!("t1 {}", a.0); 1 }
        (mut a, b) if match k { 5 => true, _ => b.0.len() == 7 } => { a.0 = "changed"; println!("t2 {} {}", a.0, b.0); 2 }
        _ => { println!("t3"); 3 }
    }
}
fn u(v: Vec<String>) -> usize {
    match v.len() {
        n if n > 3 => n,
        _ => match v { ref w if w.is_empty() => 0, w if w[0].len() > 1 => w.len() + 100, w => w.len() },
    }
}
fn s(o: Option<String>) -> String {
    match o { Some(x @ _) if x.starts_with('a') => x + "!", Some(x) => x, None => String::new() }
}
fn main() {
    println!("{}", m(Some(D("abcd")), 1));
    println!("{}", m(Some(D("abcd")), 2));
    println!("{}", m(Some(D("ab")), 2));
    println!("{}", m(None, 2));
    println!("{}", t((D("x"), D("y")), 0));
    println!("{}", t((D("z"), D("y")), 0));
    println!("{}", t((D("zz"), D("1234567")), 0));
    println!("{}", t((D("zz"), D("y")), 5));
    println!("{}", t((D("zz"), D("y")), 6));
    println!("{} {} {}", u(vec![]), u(vec!["ab".into()]), u(vec!["a".into(), "b".into()]));
    println!("{} {}", s(Some("abc".into())), s(Some("xyz".into())));
}
