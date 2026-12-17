struct Tu(u8, u16);
type TA = Tu;
fn main() { let t = TA(1, 2); let _ = t.0; }
