#[derive(Debug)]
struct Rectangle {
    height: u32,
    width: u32,
}
fn main() {
    let width1 = 30;
    let height1 = 50;

    // println!("The area is {}.", area(width1, height1));
    let dim = (30, 50);
    //println!("The area tuple is {}.", area_tuple(dim));
    let scale = 2;
    let rect = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };
    // println!("The area from struct is {}.", area_rect(&rect));
    //    println!("The rect is {rect:?}.");
    dbg!(&rect);
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn area_tuple(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

fn area_rect(r: &Rectangle) -> u32 {
    r.width * r.height
}
