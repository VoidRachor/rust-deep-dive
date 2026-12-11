fn main() {
    let value: u8 = 255;

    // Statically detectable overflow.
    // Rejected by the compiler under default lint settings.
    // let overflow = value + 1;

    // Returns None when overflow occurs.
    let checked = value.checked_add(1);

    // Wraps around the numeric range.
    let wrapped = value.wrapping_add(1);

    // Clamps the result to the maximum representable value.
    let saturated = value.saturating_add(1);

    // Returns the wrapped result and an overflow indicator.
    let overflowing = value.overflowing_add(1);

    println!("Original value: {}", value);
    println!("Checked addition: {:?}", checked);
    println!("Wrapping addition: {}", wrapped);
    println!("Saturating addition: {}", saturated);
    println!("Overflowing addition: {:?}", overflowing);
}
