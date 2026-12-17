fn main() {
    let fail = || -> ! { panic!("x") };
    let _a = Some(1u16).unwrap_or_else(fail);
}
