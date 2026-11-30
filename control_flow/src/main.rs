// Control Flow

// The most common constructs that let you control the flow of execution of Rust code are if expressions and loops.

// If expression
fn main() {
    let marks = 50;

    if marks > 90 {
        println!("A grade");
    } else if marks >= 60 {
        println!("B grade");
    } else {
        println!("Fail");
    }

    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {number}");

    // Loops
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");

    // Loop Labels
    let mut count = 0;
    'counting_loop: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_loop;
            }
            remaining -= 1;
        }

        count += 1;
    }

    println!("End count = {count}");

    // while loop
    let mut number = 0;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }
    println!("LIFTOFF!!!");

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("The value is: {}", a[index]);

        index += 1;
    }

    // for loop
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }

    // reverse the range in for loop
    for i in 1..4 {
        println!("{i}");
    }

    for i in (1..4).rev() {  // reverse the number
        println!("{i}!");
    }
}
