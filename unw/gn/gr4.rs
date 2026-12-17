#[derive(Debug)]
enum E { A(String, u8), B(u8, String), C(Option<String>) }
fn f(e: &E) -> String { match e { E::A(s, k) | E::B(k, s) if *k > 1 => format!("{}{}", s, k), _ => "x".into() } }
fn g(e: E) -> String { match e { E::A(s, 1) | E::B(1, s) if !s.is_empty() => s, E::C(Some(t)) => t, other => format!("{:?}", other) } }
fn h(e: E) -> String { match e { E::C(Some(s)) | E::A(s, _) if s.len() == 2 => s, E::A(s, _) | E::C(Some(s)) => s + "!", _ => "-".into() } }
fn main() {
    println!("{} {}", f(&E::A("a".into(), 2)), f(&E::B(0, "b".into())));
    println!("{} {} {} {}", g(E::A("p".into(), 1)), g(E::B(1, "".into())), g(E::C(Some("c".into()))), g(E::C(None)));
    println!("{} {} {} {}", h(E::C(Some("ab".into()))), h(E::A("abc".into(), 0)), h(E::C(Some("q".into()))), h(E::B(0, "z".into())));
    let v: Result<String, String> = Err("e".into());
    if let Ok(s) | Err(s) = v { println!("{}", s); }
}
