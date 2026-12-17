trait Tw { fn tw(&self) -> String; }
impl Tw for (u8, u8) { fn tw(&self) -> String { format!("u8 {}", self.0 + self.1) } }
impl Tw for Vec<i64> { fn tw(&self) -> String { format!("v {}", self.len()) } }
impl Tw for Option<f32> { fn tw(&self) -> String { format!("{:?}", self) } }
fn main() {
    println!("{}", (1, 2).tw());
    println!("{}", vec![1, 2, 3].tw());
    println!("{}", Some(1.5).tw());
    println!("{} {}", (1..=3u8).len(), (0..=200u8).len());
    let r = 2..=9i16; println!("{}", r.len());
    let mut it = (1..=3).into_iter(); println!("{:?} {:?}", it.next_back(), it.next());
}
