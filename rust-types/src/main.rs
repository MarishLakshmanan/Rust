fn main() {

    // primitve types
    let boolean: bool = true;
    let sinteger: i32 = -2; // i8, i16, i32, i64, i128
    let uinteger: u32 = 2; //u8, u16, u32
    let float : f32 = 2.0; //f64
    let suffix_integer = 2i32;
    let character : char = 'a';
    let unit_type :() = ();
    let String = String::from("Hello, World!");

    // All the above are immutable
    // sinteger = 4;

    let mut mutinteger = 4i64;
    mutinteger = 6;

    // Error! The type of a variable can't be changed.
    // boolean = true;

    // Array signature consists of Type T and length as [T; length].
    let my_array: [i32; 5] = [1, 2, 3, 4, 5];

    // Tuple is a collection of values of different types
    // and is constructed using parentheses ().
    let my_tuple = (5u32, 1u8, true, -5.04f32);

    println!("1 + 2 = {} and the value at index 4 is {}", my_array[0] + my_array[1], my_array[4]);
    print!("length of the array is {}", my_array.len())

    // Custom types


}
