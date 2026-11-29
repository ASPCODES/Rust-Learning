// Note that we defined another_function after the main function in the source code; we could have defined it before as well. Rust doesn’t care where you define your functions, only that they’re defined somewhere in a scope that can be seen by the caller.

// fn main() {
//     println!("Hello world!");

//     another_function();
// }

// fn another_function() {
//     println!("Another function.")
// }


// fn parameter_measurement(value: i32, unit: char) {
//     println!("Measurement: {value}{unit}")
// }

// fn main() {
//     parameter_measurement(5, 'h');
// }


// fn five() -> i32 {
//     5
// }

// fn main() {
//    let x = five();
//    println!("x = {x}");
// }


fn main() {
    let y = {
        let x = 6;
        x + 3
    };

    println!("y = {y}");
}
