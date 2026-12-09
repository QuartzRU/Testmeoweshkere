fn main() {
    println!("Hello, world!");
    let mut b = 67;
    b += 5;
    println!("{}", b);
    while b > 70 {
        b -= 1;
        println!("{b}");
    }
}
