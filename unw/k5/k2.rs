fn fn_<F: Fn() -> u32>(f: F) -> u32 { f() }
fn main() {
    let mut n = 0u32;
    println!("{}", fn_(|| { n += 1; n }));
}
