fn first<'a>(v: &'a mut Vec<String>) -> &'a mut String { &mut v[0] }
fn main() {
    let mut v = vec![String::from("a"), String::from("b")];
    for s in &v { print!("{} ", s); }
    let mut refs: Vec<&String> = Vec::new();
    for s in v.iter() { refs.push(s); }
    let rr = &refs;
    println!("{}", rr.len());
    drop(refs);
    v.push(String::from("c"));
    let f = first(&mut v);
    f.push('!');
    let g = &f;
    println!("{}", g);
    let mut node: &Vec<String> = &v;
    let nn = &node;
    let len = nn.len();
    node = &v;
    println!("{} {}", len, node.len());
    let mut acc = String::new();
    let mut last: Option<&String> = None;
    for s in v.iter() { let lr = &last; if lr.is_some() { acc.push(','); } acc.push_str(s); last = Some(s); }
    println!("{} {:?}", acc, last);
    let mut x = 5; let mut y = &mut x; let z = &mut y; **z += 1; println!("{}", x);
}
