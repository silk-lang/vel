#[derive(Debug, Clone)]
struct Person { name: String, age: u32, email: Option<String> }
#[derive(Debug)]
enum Msg { Quit, Move { x: i32, y: i32 }, Write(String), Color(u8, u8, u8) }
fn handle(m: &Msg) -> String { match m { Msg::Quit => "quit".into(), Msg::Move { x, y: 0 } => format!("horiz {x}"), Msg::Move { x: 0, y } => format!("vert {y}"), Msg::Move { .. } => "diag".into(), Msg::Write(s) if s.is_empty() => "empty write".into(), Msg::Write(s) => format!("write {s}"), &Msg::Color(r, _, b) => format!("rgb {r} {b}") } }
fn parse(s: &str) -> Option<(i32, i32)> { let (a, b) = s.split_once(',')?; Some((a.trim().parse().ok()?, b.trim().parse().ok()?)) }
fn first_even(v: &[i32]) -> Result<i32, String> { let Some(&x) = v.iter().find(|x| *x % 2 == 0) else { return Err(format!("no even in {:?}", v)); }; Ok(x) }
fn main() {
    let msgs = [Msg::Quit, Msg::Move { x: 3, y: 0 }, Msg::Move { x: 0, y: -2 }, Msg::Move { x: 1, y: 1 }, Msg::Write(String::new()), Msg::Write("hi".into()), Msg::Color(1, 2, 3)];
    for m in &msgs { println!("{}", handle(m)); }
    let mut p = Person { name: "Ann".into(), age: 30, email: None };
    let Person { ref name, age, .. } = p; println!("{name} {age}");
    if let Person { email: None, ref mut age, .. } = p { *age += 1; }
    println!("{:?}", p);
    match &mut p { Person { email, .. } => *email = Some("a@b".into()) }
    println!("{:?}", p.email);
    if let Some(ref e) = p.email { println!("{}", e.len()); }
    let mut opt = Some(5);
    if let Some(ref mut v) = opt { *v *= 2; }
    if let Some(v) = &mut opt { *v += 1; }
    println!("{:?}", opt);
    while let Some(v) = opt { if v > 12 { opt = None; } else { opt = Some(v + 1); } }
    println!("{:?} {:?} {:?}", parse("1, 2"), parse("1;2"), parse("x,2"));
    println!("{:?} {:?}", first_even(&[1, 3, 4]), first_even(&[1]));
    let v = vec![(1, 'a'), (2, 'b')];
    for &(n, c) in &v { print!("{n}{c} "); }
    for (i, (n, _)) in v.iter().enumerate() { print!("{i}:{n} "); }
    println!();
    let nested = ((1, 2), [3, 4]);
    let ((a, _), [_, d]) = nested; println!("{}", a + d);
    let x @ 1..=10 = 5 else { panic!() }; println!("{x}");
    let s = Some(String::from("moved"));
    if let Some(inner) = s { println!("{inner}"); }
    let pp = Person { name: "B".into(), age: 9, email: Some("e".into()) };
    let Person { name: n2, email: Some(em), .. } = pp.clone() else { return; };
    println!("{n2} {em}");
    let t = Some((1, "x"));
    if let Some((1, s)) | Some((2, s)) = t { println!("got {s}"); }
}
