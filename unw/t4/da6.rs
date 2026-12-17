// negative: type mismatch
fn main() {
    let mut a = 1u8;
    let mut b = 2u8;
    (a, b) = (1u8, "x");
    let _ = (a, b);
}
