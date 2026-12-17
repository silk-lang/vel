fn main() {
    let f = || 5i32;
    let _a: u8 = Some(4u8).unwrap_or_else(f);
}
