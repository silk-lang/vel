#[derive(Debug)]
enum Expr { Num(i64), Add(Box<Expr>, Box<Expr>), Mul(Box<Expr>, Box<Expr>), Neg(Box<Expr>) }
use Expr::*;
fn eval(e: &Expr) -> i64 { match e { Num(n) => *n, Add(a, b) => eval(a) + eval(b), Mul(a, b) => eval(a) * eval(b), Neg(a) => -eval(a) } }
fn simplify(e: Expr) -> Expr { match e { Add(a, b) => match (simplify(*a), simplify(*b)) { (Num(0), x) | (x, Num(0)) => x, (x, y) => Add(Box::new(x), Box::new(y)) }, Mul(a, b) => match (simplify(*a), simplify(*b)) { (Num(1), x) | (x, Num(1)) => x, (Num(0), _) | (_, Num(0)) => Num(0), (x, y) => Mul(Box::new(x), Box::new(y)) }, Neg(a) => match simplify(*a) { Neg(x) => *x, x => Neg(Box::new(x)) }, x => x } }
fn classify(n: i32) -> &'static str { match n { i32::MIN..=-1 => "neg", 0 => "zero", 1 | 2 | 3 => "small", 4..=99 => "mid", _ => "big" } }
fn ch(c: char) -> u8 { match c { 'a'..='z' => 1, 'A'..='Z' => 2, '0'..='9' => 3, _ => 0 } }
fn main() {
    let e = Add(Box::new(Mul(Box::new(Num(1)), Box::new(Num(7)))), Box::new(Neg(Box::new(Neg(Box::new(Num(0)))))));
    println!("{}", eval(&e));
    println!("{:?}", simplify(e));
    for n in [-5, 0, 2, 50, 1000] { print!("{} ", classify(n)); }
    println!();
    println!("{:?}", "aZ9_".chars().map(ch).collect::<Vec<_>>());
    let pair = (3, -3);
    match pair { (x, y) if x + y == 0 => println!("opposites {x}"), (x, _) if x % 2 == 1 => println!("odd"), _ => println!("none") }
    let msg = match 42u8 { n @ 0..=9 => format!("digit {n}"), n @ (10 | 20 | 42) => format!("special {n}"), n => format!("other {n}") };
    println!("{msg}");
    let v = vec![1, 2, 3, 4, 5];
    match v.as_slice() { [first, .., last] => println!("{first} {last}"), _ => {} }
    match &v[..] { [a, b, rest @ ..] => println!("{a} {b} {:?}", rest), _ => {} }
    match &v[..] { [.., x, _] => println!("{x}"), _ => {} }
    for s in [&[][..], &[1][..], &[1, 2][..], &[1, 2, 3][..]] {
        let d = match s { [] => "empty".to_string(), [x] => format!("one {x}"), [x, y] => format!("two {x}{y}"), [x, .., y] => format!("many {x}..{y}") };
        println!("{d}");
    }
    let arr = [1, 2, 3];
    let [a, b, c] = arr; println!("{}", a + b + c);
    if let [x, rest @ ..] = &arr[..] { println!("{x} {:?}", rest); }
    let opt = Some(Some(3));
    if let Some(Some(n @ 1..=5)) = opt { println!("nested {n}"); }
    let r: Result<i32, String> = Err("boom".into());
    match &r { Ok(v) => println!("{v}"), Err(e) if e.len() > 3 => println!("long err {e}"), Err(e) => println!("{e}") }
    let t = (1, (2.5, "x"), [4, 5]);
    let (one, (f, s), [_, five]) = t; println!("{one} {f} {s} {five}");
    let x = 5u32;
    let kind = match x { 0 => "z", n if n % 2 == 0 => "even", _ => "odd" }; println!("{kind}");
    match (true, false) { (true, true) => println!("tt"), (true, _) => println!("t_"), _ => println!("__") }
    let b: Box<i32> = Box::new(7); match *b { 7 => println!("seven"), _ => {} }
    let refs = &(1, 2); let &(p, q) = refs; println!("{}", p * q);
    match "hello" { "hi" | "hello" => println!("greeting"), _ => println!("?") }
    match String::from("abc").as_str() { "abc" => println!("abc!"), _ => {} }
    let n = 7; match n { x if x > 5 && x < 10 => println!("{x} in range"), _ => {} }
    match 'x' { c @ ('a' | 'x' | 'z') => println!("{c}"), _ => {} }
    match 3.5f64 { x if x < 0.0 => println!("neg"), x => println!("{x}") }
    match 200u8 { 0..=127 => println!("lo"), 128.. => println!("hi") }
    match -1i64 { ..=-1 => println!("negative"), _ => {} }
}
