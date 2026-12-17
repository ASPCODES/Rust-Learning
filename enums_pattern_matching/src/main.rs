mod control_flow;
mod practice_question;

// Enums
enum Message {
    Quit,                       // no data
    Move {x: i32, y: i32},      // named fields, like a struct
    Write(String),              // a single String
    ChangeColor(i32, i32, i32), // three integers
}

impl Message {
    // Enums can have methods too, just like structs
    fn describe(&self) {
        match self {
            Message::Quit => println!("Quit"),
            Message::Move { x, y } => println!("Move to {x}, {y}"),
            Message::Write(text) => println!("write:{text}"),
            Message::ChangeColor(r,g ,b ) => println!("Color: {r}, {g}, {b}"),
        }
    }
}

fn main() {
    let messages  = [
        Message::Quit,
        Message::Move { x: 3, y: 7 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 0, 0),
    ];

    // ALl four have the same type: Message
    for m in &messages {
        m.describe();
    }
}


// enum Option<T> {
//     None,    // there is no value
//     Some(T), // there is a value of type T
// }




// fn main() {
//     let a: i32 = 5;
//     let b: Option<i32> = Some(10);

//     // let sum = a + b; // ERROR: cannot add Option<i32> to i32

//     // unwrap_or gives the inner value, or a default if it is None
//     let sum = a + b.unwrap_or(0);
//     println!("{sum}"); // 15
// }



// 3. Catch-all: other and _

// fn main() {
//     let dice: u8 = 9;

//     match dice {
//         3 => println!("Get a hat"),
//         7 => println!("Lose a hat"),
//         other => println!("Move {other} steps"), // uses the value
//     }

//     match dice {
//         3 => println!("Get a hat"),
//         7 => println!("Lose a hat"),
//         _ => (), // ignore everything else and do nothing
//     }
// }

// Always write the catch-all last; otherwise, the arms below it will never run.




// 3. if let aur let...else

// fn main() {
//     let max = Some(3);

//     // Long way
//     match max {
//         Some(m) => println!("Max is {m}"),
//         _ => (),
//     }

//     // Short way: same behaviour
//     if let Some(m) = max {
//         println!("Max is {m}");
//     } else {
//         println!("No max set"); // `else` is optional
//     }
// }

// Read `if let Some(m) = max` as: "if the shape of max matches Some(m), then bind the inner value to m." Here, `=` is not comparison; it is pattern matching.


// 3. let...else: extract a value, otherwise exit

// fn show_double(input: Option<i32>) {
//     // If the pattern fails, the `else` block must leave the function
//     let Some(n) = input else {
//         println!("Nothing to double");
//         return;
//     };

//     // `n` is available for the rest of the function
//     println!("Double is {}", n * 2);
// }

// fn main() {
//     show_double(Some(4)); // Double is 8
//     show_double(None);    // Nothing to double
// }

// in this logic works without adding extra nesting



// summary

// When to use which construct?

// Situation                                  Use
// 1. When all cases need to be handled       match

// 2. When only one case needs action         if let

// 3. When a value is needed or return        let...else