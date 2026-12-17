struct Tu(u8, u16);
type TA = Tu;
fn main() { let t = Tu(1, 2); let TA(a, _) = t; let _ = a; }
