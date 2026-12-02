// Stack vs Heap

// Stack Examples
// i32, f64, char, bool

// Heap Examples
// String, Vec

// Scope
fn main() {
    // `s` is owned by main and valid from here until main ends
    let s = "hello";

    {
        // `x` is declared inside this inner scope
        let x = "hey from x";
        println!("{}", x); // Works: x is still in scope
    } // x goes out of scope here and is dropped

    // println!("{}", x); // ERROR: x is not accessible outside its scope
    println!("{}", s); // Works: s is still valid

    // &str (literal) vs String
    // String literal: hard-coded in the binary, cannot grow
    let _literal = "hello";

    // String type: allocated on the heap, can grow
    let mut s = String::from("hello");

    // Push more text. Possible only because memory is on the heap
    s.push_str(" world");

    println!("{}", s); // Output: hello world

    // move
    let s1 = String::from("hello");

    // Ownership MOVES from s1 to s2.
    // Only pointer, length and capacity are copied; heap data is not duplicated
    let s2 = s1;

    // println!("{}", s1); // ERROR: borrow of moved value `s1`
    // s1 is no longer valid, so no double free can happen

    println!("{}", s2); // Works: s2 is the only owner now

    // Clone (Deep Copy)
    let s1 = String::from("hello");

    // clone() makes a real deep copy: new heap allocation + data copied
    // This is expensive, so Rust forces us to write it explicitly
    let mut s2 = s1.clone();

    // Both are independent owners of separate heap memory
    s2.push_str(" world");

    println!("s1 = {}", s1); // hello
    println!("s2 = {}", s2); // hello world

    // Copy Trait (Stack-only data)
    let x = 5;

    // i32 implements the Copy trait, so the value is copied, not moved
    let y = x;

    // Both x and y remain valid
    println!("x = {}, y = {}", x, y);

    // Functions aur Ownership
    fn takes_ownership(s: String) {
        println!("Inside function: {}", s);
    } // `s` goes out of scope here, so drop is called and heap memory is freed

    fn makes_copy(n: i32) {
        println!("Inside function: {}", n);
    } // `n` goes out of scope, but i32 is on the stack so nothing special happens

    let name = String::from("Aman");
    takes_ownership(name); // Ownership of `name` MOVES into the function

    // println!("{}", name); // ERROR: `name` was moved and already dropped

    let num = 10;
    makes_copy(num); // i32 is Copy, so a copy is passed

    println!("{}", num); // Works: num is still valid

    // Ownership Transfer from Return Values
    fn gives_ownership() -> String {
        // Create a String inside the function
        let s = String::from("hello from gives_ownership");
        s // Returning moves ownership to the caller
    }

    fn takes_and_gives_back(s: String) -> String {
        println!("Got: {}", s);
        s // Return the same String to hand ownership back
    }
    // `s1` becomes the new owner of the returned String
    let s1 = gives_ownership();

    // Ownership goes into the function and comes back into `s2`
    let s2 = takes_and_gives_back(s1);

    // `s1` is moved, so only `s2` is usable now
    println!("{}", s2);



    // Takes ownership, calculates length, returns BOTH the string and the length
    fn calculate_length(s: String) -> (String, usize) {
        // Calculate length before returning s (s is moved on return)
        let length = s.len();
        (s, length) // Give the string back along with the result
    }
    let s = String::from("Aman");

    // Destructure the tuple to get ownership back and the length
    let (s1, len) = calculate_length(s);

    println!("The length of '{}' is {}.", s1, len); // 11
}
