// The match Control Flow


// match is like a coin sorting machine. The value is checked against patterns from top to bottom, and the code for the first pattern that matches is executed.

#[derive(Debug)] // lets us print the value with {:?}
enum State {
    Alaska,
    Texas,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(State), // this variant carries data
}

fn value_in_cents(coin: Coin) -> u8 {
    // `match` is an expression, so its result is returned
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        // `state` binds to the data stored inside Quarter
        Coin::Quarter(state) => {
            println!("Quarter from {state:?}");
            25
        }
    }
}

fn main() {
    let total = value_in_cents(Coin::Penny)
        + value_in_cents(Coin::Nickel)
        + value_in_cents(Coin::Dime)
        + value_in_cents(Coin::Quarter(State::Alaska))
        + value_in_cents(Coin::Quarter(State::Texas));

    println!("Total: {total}"); // 66
}
