use std::collections::HashMap;
use std::rc::Rc;
struct N<'a>(&'a u8, String);
struct W<'a> { v: Vec<&'a u8>, s: String }
fn main() {
    let mut a = 1u8; let v: Vec<&u8> = vec![&a]; a = 2; println!("{}", a);
    let mut b = 1u8; let bx: Box<&u8> = Box::new(&b); b = 2; println!("{}", b);
    let mut c = 1u8; let n = N(&c, String::new()); c = 2; println!("{}", c);
    let mut d = 1u8; let w = W { v: vec![&d], s: String::new() }; d = 2; println!("{}", d);
    let mut e = 1u8; let mut m: HashMap<u8, &u8> = HashMap::new(); m.insert(1, &e); e = 2; println!("{}", e);
    let mut f = 1u8; let r = Rc::new(&f); f = 2; println!("{}", f);
    let mut g = 1u8; let o: Option<Box<(&u8, Vec<String>)>> = Some(Box::new((&g, vec![]))); g = 2; println!("{}", g);
    let mut h = 1u8; let mut hv = vec![&h]; hv = Vec::new(); h = 2; println!("{} {}", h, hv.len());
    let r2: (String, &String);
    { let s = String::new(); r2 = (String::new(), &s); }
}
