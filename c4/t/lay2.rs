use std::mem::offset_of;
struct S1(u8, u8, u16);
fn main() {
    println!("t3 {} {} {}", offset_of!((u8,u8,u16), 0), offset_of!((u8,u8,u16), 1), offset_of!((u8,u8,u16), 2));
    println!("t2 {} {}", offset_of!((u8,u16), 0), offset_of!((u8,u16), 1));
    println!("t4 {} {} {}", offset_of!((u8,u32,u8), 0), offset_of!((u8,u32,u8), 1), offset_of!((u8,u32,u8), 2));
    println!("s1 {} {} {}", offset_of!(S1, 0), offset_of!(S1, 1), offset_of!(S1, 2));
    println!("t5 {} {} {}", offset_of!((u16,u8,u8), 0), offset_of!((u16,u8,u8), 1), offset_of!((u16,u8,u8), 2));
    println!("t6 {} {} {}", offset_of!((u8,u16,u8), 0), offset_of!((u8,u16,u8), 1), offset_of!((u8,u16,u8), 2));
    let _ = S1(1,2,3);
}
