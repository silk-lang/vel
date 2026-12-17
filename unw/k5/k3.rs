fn mut_<F: FnMut() -> u32>(mut f: F) -> u32 { f() }
fn main() {
    let t = String::from("bb");
    println!("{}", mut_(move || { drop(t); 2 }));
}
