const A: i8 = -128; const B: i16 = -(32768); const C: i64 = -9223372036854775808; const D: i128 = -170141183460469231731687303715884105728;
static S: i32 = -2147483648;
fn main() { println!("{} {} {} {} {}", A, B, C, D, S); let a = [0u8; (-(-3i32)) as usize]; println!("{}", a.len()); }
