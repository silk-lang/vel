struct D(&'static str);
fn main() { let arr = [D("a"), D("b")]; let [_, x] = arr; let [y, _] = arr; let [.., z] = arr; }
