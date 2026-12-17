#[derive(Debug)]
struct Point { x: i32, y: i32 }
#[derive(Debug)]
struct Line { a: Point, b: Point, name: &'static str }
#[derive(Debug)]
struct Unit;
#[derive(Debug)]
struct Tup(i32, String, Unit);
fn main() {
    let l = Line { a: Point { x: 1, y: -2 }, b: Point { x: 3, y: 4 }, name: "diag\n\"q\"" };
    println!("{:?}", l);
    println!("{:#?}", l);
    println!("{:?}", Tup(5, "s".to_string(), Unit));
    println!("{:#?}", Tup(5, "s".to_string(), Unit));
}
