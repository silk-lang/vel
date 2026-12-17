fn main() {
    for (a, b) in [(7i32, 3i32), (-7, 3), (7, -3), (-7, -3), (0, 5), (i32::MIN + 1, 7)] {
        println!("{a} {b}: / {} % {} div_euclid {} rem_euclid {}", a / b, a % b, a.div_euclid(b), a.rem_euclid(b));
    }
    println!("{} {}", (-7.5f64).rem_euclid(2.0), (-7.5f64).div_euclid(2.0));
    println!("{} {}", 7.5f64 % 2.0, -7.5f64 % 2.0);
    println!("{:?} {:?}", (-7i32).checked_rem_euclid(0), i32::MIN.checked_div_euclid(-1));
    println!("{}", (-1i32).wrapping_rem_euclid(5));
}
