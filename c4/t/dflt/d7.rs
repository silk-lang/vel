fn main() {
    let s: &str = Default::default(); let m: &mut str = Default::default();
    let sl: &[u8] = Default::default();
    println!("{:?} {:?} {:?} {}", s, m, sl, <&str>::default().len());
    let o: Option<&str> = None; println!("{}", o.unwrap_or_default());
}
