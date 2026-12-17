static S: i32 = 1;
fn name(i: usize) -> &'static str { if i == 0 { "zero" } else { "many" } }
fn main() {
    let c = std::env::args().count() > 5;
    let a: &'static str = if c { "a" } else { "b" };
    let b: &'static str = name(1);
    let v: &'static [i32] = &[1, 2, 3];
    let r: &'static i32 = &S;
    let names = ["x", "y", "z"];
    let mut out = Vec::new();
    for i in 0..3 { let k: &'static str = names[i]; out.push(k); }
    let words: Vec<&'static str> = vec!["p", "q"];
    for s in words.iter() { let t: &'static str = s; out.push(t); }
    let mut w = words.clone();
    w.push("r");
    let first: &'static str = w[0];
    w.clear();
    println!("{} {} {:?} {} {:?} {}", a, b, v, r, out, first);
}
