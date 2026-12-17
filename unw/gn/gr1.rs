struct D(String);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
enum E { A(D, u8), B(u8, D), C }
fn m(v: Result<String, String>) -> String { match v { Ok(s) | Err(s) if s.len() > 1 => s, Ok(_) => "o".into(), Err(e) => e } }
fn n(e: E, lim: u8) -> String {
    match e {
        E::A(d, k) | E::B(k, d) if k < lim => format!("first {} {}", d.0, k),
        E::A(d, _) => format!("A {}", d.0),
        E::B(_, d) => format!("B {}", d.0),
        E::C => "C".into(),
    }
}
fn p(v: (Option<String>, Result<u8, u8>)) -> String {
    match v {
        (Some(s), Ok(k) | Err(k)) if k > 2 => format!("{} {}", s, k),
        (Some(s), _) => s,
        (None, _) => "none".into(),
    }
}
fn q(v: Option<Option<String>>) -> String {
    match v { Some(Some(s)) | Some(Some(s)) if s.is_empty() => "empty".into(), Some(Some(s)) => s, _ => "-".into() }
}
fn main() {
    println!("{} {} {}", m(Ok("ab".into())), m(Ok("a".into())), m(Err("e".into())));
    println!("{}", m(Err("xyz".into())));
    println!("{}", n(E::A(D("a".into()), 1), 5));
    println!("{}", n(E::A(D("b".into()), 9), 5));
    println!("{}", n(E::B(1, D("c".into())), 5));
    println!("{}", n(E::B(9, D("d".into())), 5));
    println!("{}", n(E::C, 5));
    println!("{} {} {}", p((Some("s".into()), Ok(3))), p((Some("t".into()), Err(1))), p((None, Ok(9))));
    println!("{} {}", q(Some(Some(String::new()))), q(Some(Some("z".into()))));
}
