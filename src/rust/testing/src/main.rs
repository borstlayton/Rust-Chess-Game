fn main() {
    let a = [1, 2, 3, 4, 5];

    let slice = &a[0..];
    let length = slice.len();

    assert_eq!(slice, &[1, 2, 3, 4, 5]);

    println!("slice length is: {length}")
}
