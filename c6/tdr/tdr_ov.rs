trait T { const A: u32 = 3; const B: u32 = Self::A * 2; }
struct Y; impl T for Y { const A: u32 = 10; }
struct Z; impl T for Z {}
static S: [u8; Y::B as usize] = [0; 20];
struct W { a: [u8; <Z as T>::B as usize] }
fn main() { println!("{} {}", S.len(), W { a: [0; 6] }.a.len()); }
