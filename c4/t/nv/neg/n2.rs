fn main() {
    let f = || { panic!() };
    let _a = Some(4u8).unwrap_or_else(f);
    let _b = Some("s").unwrap_or_else(f);
}
