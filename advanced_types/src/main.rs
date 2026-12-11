use std::fmt;
use std::io::Error;

fn main() {
    type Kilometers = i32;

    let x: i32 = 5;
    let y: Kilometers = 5;

    println!("x + y = {}", x + y);

    let f: Box<dyn Fn() + Send + 'static> = Box::new(|| println!("hi"));

    fn takes_long_types(f: Box<dyn Fn() + Send + 'static>) {}

    type Thunk = Box<dyn Fn() + Send + 'static>;

    let f: Thunk = Box::new(|| println!("hi"));

    fn takes_long_types_2(f: Thunk) {}

    print!("forever");


    let s1: &str = "Hello there!";
    let s2: &str = "How's it going?";

    loop {
        print!("and ever ");
    }
}

fn generic<T>(t: T) {}

fn generic2<T: Sized>(t: T) {}

fn generic3<T: ?Sized>(t: &T) {}

// impl <T> Option<T> {
//     pub fn unwrap(self) -> T {
//         match self {
//             Some(val) => val,
//             None => panic!("Called 'Option::unwrap()', on a 'None' value"),
//         }
//     }
// }

type Result<T> = std::result::Result<T, std::io::Error>;

pub trait Write {
    fn write(&mut self, buf: &[u8]) -> Result<()>;
    fn flush(&mut self) -> Result<()>;

    fn write_all(&mut self, buf: &[u8]) -> Result<()>;
    fn write_fmt(&mut self, fmt: fmt::Arguments) -> Result<()>;
}