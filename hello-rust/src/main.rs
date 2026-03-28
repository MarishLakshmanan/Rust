fn main() {
    println!("Hello, World!");

    // --- Ownership (each value has exactly one owner) ---

    // `String` data lives on the heap; assigning *moves* ownership (no implicit deep copy).
    let s1 = String::from("hello");
    let s2 = s1; // `s1` moved into `s2` — `s1` is no longer valid here
    println!("{s2}");
    // println!("{s1}"); // error: value borrowed after move

    // Small fixed-size types like `i32` implement `Copy` — assignment copies bits, both names stay valid.
    let n1 = 42;
    let n2 = n1;
    println!("n1={n1} n2={n2}");

    // Borrowing: `&T` is a shared reference — read without taking ownership.
    let owned = String::from("borrow");
    print_len(&owned);
    println!("still have: {owned}");

    // `&mut T`: at most one mutable borrow to the same data at a time (prevents data races).
    let mut m = String::from("hi");
    append_exclaim(&mut m);
    println!("{m}");
}

fn print_len(s: &String) {
    println!("len = {}", s.len());
}

fn append_exclaim(s: &mut String) {
    s.push('!');
}
