fn main() {
    let value = 10;

    {
        // The initializer references the outer binding.
        let value = value * 2;
        println!("A: {}", value);

        // A new binding with a different type.
        let value = "Hello Rust";
        println!("B: {}", value);
    }

    // The outer binding becomes accessible again.
    println!("C: {}", value);
}
