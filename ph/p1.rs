use std::panic;
fn main() {
    let _ = panic::catch_unwind(|| panic!("first {}", 1));
    let _ = panic::catch_unwind(|| panic!("second"));
    let h = std::thread::Builder::new().name("worker".into()).spawn(|| panic!("in worker")).unwrap();
    let _ = h.join();
    let h = std::thread::spawn(|| panic!("in unnamed"));
    let _ = h.join();
    let _ = panic::catch_unwind(|| panic::panic_any(42));
    let _ = panic::catch_unwind(|| { let v: Vec<i32> = vec![]; v[3] });
    let _ = panic::catch_unwind(|| { let o: Option<i32> = None; o.unwrap() });
    panic!("final");
}
