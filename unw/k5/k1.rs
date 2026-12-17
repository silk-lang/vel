fn fn_<F: Fn() -> u32>(f: F) -> u32 { f() }
fn mut_<F: FnMut() -> u32>(mut f: F) -> u32 { f() }
fn once<F: FnOnce() -> u32>(f: F) -> u32 { f() }
fn main() {
    let s = String::from("a");
    let mut n = 0u32;
    println!("{}", fn_(|| s.len() as u32));
    println!("{}", mut_(|| { n += 1; n }));
    println!("{}", mut_(|| s.len() as u32));
    let t = String::from("bb");
    println!("{}", once(move || { drop(t); 2 }));
    let u = String::from("ccc");
    println!("{}", fn_(move || u.len() as u32));
}
