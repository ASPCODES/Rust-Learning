struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let r =  Rectangle { width: 50, height: 20};
    println!("{}", r.area());   // instance.method()
}
