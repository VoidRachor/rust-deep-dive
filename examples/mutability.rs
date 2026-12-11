fn main() {
    // Immutable binding
    let number = 10;
    println!("Immutable value: {}", number);

    // The following assignment would not compile.
    // number = 20;

    // Mutable binding
    let mut value = 10;
    println!("Initial mutable value: {}", value);

    value = 20;
    println!("Updated mutable value: {}", value);

    // Mutability allows changing the value, not its type.
    // value = "Hello Rust";
}
