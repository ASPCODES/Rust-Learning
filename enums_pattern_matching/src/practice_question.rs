enum Shape {
    Circle(f64),            // holds the radius
    Rectangle(f64, f64)     // holds width and height
}

fn area(shape: Shape) -> f64 {
    match shape {
        // `r` is the radius taken out of Circle
        Shape::Circle(r) => std::f64::consts::PI * r * r,

        // `w` and `h` are taken out of Rectangle
        Shape::Rectangle(w, h) => w * h,
    }
}

fn main() {
    let c = Shape::Circle(4.0);
    let r = Shape::Rectangle(3.0, 4.0);

    println!("Circle area: {}", area(c));
    println!("Rectangle area: {}", area(r));
}
