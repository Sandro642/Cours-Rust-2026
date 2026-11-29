//use std::ops::Add;

use std::fmt;
use std::fmt::Formatter;

trait Add<Rhs=Self> {
    type Output;
    fn add(self, rhs: Rhs) -> Self::Output;
}

fn main() {
    // assert_eq!(
    //     Point {x: 1, y: 0} + Point { x:2, y: 3},
    //     Point {x: 3, y: 3}
    // );

    let une_personne = Humain;
    une_personne.voler();
    Pilote::voler(&une_personne);
    Magicien::voler(&une_personne);

    println!(
        "Un bébé chien s'appelle {}",
        <Chien as Animal>::nom_bebe(),
    );

    let w = Enveloppe(vec![String::from("Hello"), String::from("world")]);
    println!("w = {}", w);
}

pub trait Iterator<T> {
    type Item;

    fn next(&mut self) -> Option<T>;
}


#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

struct Metres(u32);
struct Millimetres(u32);

impl Add<Metres> for Millimetres {
    type Output = Millimetres;
    fn add(self, other:Metres) -> Millimetres {
        Millimetres(self.0 + (other.0 * 1000))
    }
}

trait Pilote {
    fn voler(&self);
}

trait Magicien {
    fn voler(&self);
}

struct Humain;

impl Pilote for Humain {
    fn voler(&self) {
        println!("Test 1");
    }
}

impl Magicien for Humain {
    fn voler(&self) {
        println!("test2");
    }
}

impl Humain {
    fn voler(&self) {
        println!("Test 3");
    }
}

trait Animal {
    fn nom_bebe() -> String;
}

struct Chien;

impl Chien {
    fn nom_bebe() -> String {
        String::from("Spot")
    }
}

impl Animal for Chien {
    fn nom_bebe() -> String {
        String::from("Chiot")
    }
}

trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let valeur = self.to_string();
        let largeur = valeur.len();

        println!("{}", "*".repeat(largeur + 4));
        println!("*{}*", " ".repeat(largeur + 2));
        println!("* {} *", valeur);
        println!("*{}*", " ".repeat(largeur + 2));
        println!("{}", "*".repeat(largeur + 4));
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl  OutlinePrint for Point {}

struct Enveloppe(Vec<String>);

impl fmt::Display for Enveloppe {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

