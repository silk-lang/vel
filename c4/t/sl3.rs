use std::hint::black_box as b;
fn msg(f: impl FnOnce() + std::panic::UnwindSafe) {
    let e = std::panic::catch_unwind(f).unwrap_err();
    println!("{}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap());
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    msg(|| { let mut s = String::from("héllo"); s.replace_range(..b(2), "x"); });
    msg(|| { let mut s = String::from("héllo"); s.replace_range(b(2)..b(3), "x"); });
    msg(|| { let mut s = String::from("héllo"); s.replace_range(b(0)..b(9), "x"); });
    msg(|| { let mut a = [1, 2, 3]; a.clone_from_slice(&[1, 2]); });
    msg(|| { let mut a = [1, 2, 3]; a.swap(b(0), b(5)); });
    msg(|| { let a = [1, 2, 3]; let _ = a.split_at(b(5)); });
    msg(|| { let mut v = vec![1, 2, 3]; v.insert(b(5), 1); });
    msg(|| { let mut v = vec![1, 2, 3]; v.remove(b(5)); });
    msg(|| { let mut v = vec![1, 2, 3]; v.swap_remove(b(5)); });
    msg(|| { let mut v = vec![1, 2, 3]; v.split_off(b(5)); });
    msg(|| { let mut v = vec![1, 2, 3]; v.drain(b(2)..b(1)); });
    msg(|| { let mut v = vec![1, 2, 3]; v.rotate_left(b(5)); });
    msg(|| { let v = vec![1, 2, 3]; let _ = v.windows(b(0)); });
    msg(|| { let v = vec![1, 2, 3]; let _ = v.repeat(b(usize::MAX)); });
    msg(|| { let mut v = [1, 2, 3]; v.copy_within(b(1)..b(5), 0); });
    msg(|| { let o: Option<i32> = b(None); o.expect("boom"); });
    msg(|| { let r: Result<i32, &str> = b(Err("bad")); r.unwrap(); });
    msg(|| { let r: Result<i32, &str> = b(Err("bad")); r.expect("ctx"); });
    msg(|| { let r: Result<&str, i32> = b(Ok("x")); r.unwrap_err(); });
    msg(|| { let o: Option<i32> = b(None); o.unwrap(); });
    msg(|| { let _ = "abc".parse::<i32>().unwrap(); });
    // from_digit
    msg(|| { let _ = 10u8.checked_div(0).unwrap(); });
    msg(|| { let _ = std::iter::repeat(1).step_by(b(0)); });
    msg(|| { let _ = (1..10).step_by(b(0)); });
    msg(|| { let _ = std::char::from_u32(0x110000).unwrap(); });
    msg(|| { let mut v: Vec<i32> = Vec::with_capacity(b(usize::MAX)); v.push(1); });
}
