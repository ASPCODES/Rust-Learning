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

/* Quick Summary */

// 1. fn name(param: Type) -> ReturnType { ... } is the format of a function.

// 2. Writing the type of each parameter is mandatory.

// 3. Naming follows snake_case.

// 4. A statement does not return a value; an expression does.

// 5. If you write the last expression without a semicolon, it becomes the return value.

// 6. Adding an extra ; causes a return type mismatch error.