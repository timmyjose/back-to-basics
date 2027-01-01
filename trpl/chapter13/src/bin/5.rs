fn main() {
    let example_closure = |x| x;

    let res = example_closure(String::from("hello"));
    assert_eq!(res, "hello");

    // this does not work since `String` has been marked as the concrete type due to the
    // invocationn above.
    // Closures have anonymous, concrete types for inputs and outputs, which cannot be changed.
    //let res = example_closure(42);
    //assert_eq!(res, 42);
}
