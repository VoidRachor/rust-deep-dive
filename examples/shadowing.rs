fn main() {
    // Shadowing creates a new binding.
    let value = 10;
    println!("Original value: {}", value);

    let value = 20;
    println!("Shadowed value: {}", value);

    // Shadowing allows changing the type.
    let value = "Hello Rust";
    println!("Shadowed string value: {}", value);

    // Mutability is not inherited by a shadowing binding.
    let mut number = 10;
    println!("Initial number: {}", number);

    number = 20;
    println!("Mutated number: {}", number);

    let number = number * 2;
    println!("New immutable binding: {}", number);

    // The following assignment would not compile.
    // number = 50;
}
