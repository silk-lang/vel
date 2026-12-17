fn g<T: Default + std::fmt::Debug, const N: usize>() -> String { let a = const { N * 2 }; let b = const { std::mem::size_of::<T>() }; format!("{} {} {:?}", a, b, T::default()) }
fn main() {
    let v = const { let x = 5; let y = { let z = x + 1; z * 2 }; y + x };
    let f = const { |a: i32| a + 1 };
    println!("{} {} {}", v, f(2), g::<u16, 4>());
    let arr = [1, 2]; let k = "three"; println!("{} {:?}", k, arr);
    let w = const { [0u8; 3] }; println!("{:?}", w);
    let s = const { "abc".len() }; println!("{}", s);
}
