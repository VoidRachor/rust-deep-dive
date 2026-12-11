fn main() {
    // Narrowing conversion using `as`.
    // Higher-order bits are discarded.
    let a: u16 = 256;
    let b = a as u8;

    println!("Original value: {}", a);
    println!("Narrowing cast: {}", b);

    // Infallible widening conversion.
    let a: u8 = 255;
    let b = u16::from(a);

    println!("Infallible conversion: {}", b);

    // From<u16> is not implemented for u8 because
    // not every u16 value can be represented as a u8.
    // let b = u8::from(256u16);

    // Successful fallible conversion.
    let valid_value: u16 = 255;
    let result = u8::try_from(valid_value);

    println!("Valid conversion: {:?}", result);

    // Failed fallible conversion.
    let invalid_value: u16 = 256;
    let result = u8::try_from(invalid_value);

    println!("Invalid conversion: {:?}", result);

    // Production scenario:
    // An external API supplies a u16 quantity,
    // but the internal protocol requires a u8.
    let external_quantity: u16 = 256;

    let cast_quantity = external_quantity as u8;
    let checked_quantity = u8::try_from(external_quantity);
    let saturated_quantity = external_quantity.min(255) as u8;

    println!("\nExternal API quantity conversion");
    println!("Original quantity: {}", external_quantity);
    println!("Unchecked cast: {}", cast_quantity);
    println!("Checked conversion: {:?}", checked_quantity);
    println!("Saturated quantity: {}", saturated_quantity);

    // Prefer TryFrom when silently modifying external
    // input would violate business semantics or data integrity.
}
