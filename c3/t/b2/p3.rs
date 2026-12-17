fn main() {
    let mut v: Vec<u8> = Vec::new();
    for i in 0..3u8 { let x = i; let r = &x; v.push(*r); }
    let mut total = 0; for i in 0..3 { let s = format!("{}", i); let t = &s; total += t.len(); }
    let mut last = String::new(); for i in 0..2 { let s = i.to_string(); last.push_str(&s); }
    let mut a = 1; loop { let b = &a; if *b > 3 { break; } a += 1; }
    println!("{:?} {} {} {}", v, total, last, a);
}
