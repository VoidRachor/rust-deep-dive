fn main() {
    // Default integer type: i32
    let a = 42;

    // Explicit type annotation
    let b: i64 = 42;

    // Numeric literal suffix
    let c = 42u64;

    println!("Default integer: {}", a);
    println!("Explicit i64: {}", b);
    println!("Suffixed u64: {}", c);

    // Type inference from subsequent usage.
    // Both bindings are inferred or declared as i64.
    let a = 10;
    let b: i64 = a;

    println!("Inferred i64: {}", a);
    println!("Assigned i64: {}", b);

    // Rust does not perform implicit numeric widening.
    let a: i32 = 10;

    // The following assignment would not compile.
    // let b: i64 = a;

    // Explicit numeric conversion.
    let b = a as i64;

    println!("Converted i32 to i64: {}", b);
}
