struct S;
trait T { const K: u32; }
impl T for S { const K: u32 = 9; }
fn main() {
    let a = <S as T>::K; let b = char::MAX;
    println!("{} {:?}", a, b);
    println!("{} {}", 9 == <S as T>::K, 'x' == char::MAX);
    let r = match 9u32 { <S as T>::K => 1, _ => 2 }; let q = match char::MAX { char::MAX => 1, _ => 2 };
    println!("{} {}", r, q);
}
