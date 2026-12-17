trait Tw { fn tw(&self); } impl Tw for (u8, u8) {} impl Tw for (u16, u8) {} fn main() { (1, 2).tw(); }
