fn main() {}

fn create_dangling() -> &u32 {
    let x = 5;
    &x
}
