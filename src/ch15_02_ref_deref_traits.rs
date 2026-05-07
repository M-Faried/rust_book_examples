use std::ops::{Deref, DerefMut};

pub fn ch15_02_ref_deref_traits() {
    println!("\nch15_02_ref_deref_traits");
    example_1();
    example_2();
    example_3();
    example_4();
    example_5();
}

fn example_1() {
    let x = 5;
    let y = &x;
    assert_eq!(5, x);
    assert_eq!(5, *y); // dereferencing
    assert_eq!(&5, y);
    println!("End of Example 1!");
}

fn example_2() {
    let x = 5;
    let y = Box::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y); // derferencing
    // assert_eq!(&5, y); // won't work can't compare `&{integer}` with `Box<{integer}>`
    println!("End of Example 2!");
}

// Defining Our Own Smat Pointer (Dereferencing)

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(t: T) -> MyBox<T> {
        MyBox(t)
    }
}

fn example_3() {
    let x = 5;
    let _y = MyBox::new(x);

    assert_eq!(5, x);
    // the following won't work till the deref interface is implemented
    // assert_eq!(5, *y); // won't work: type `MyBox<{integer}>` cannot be dereferenced
    println!("End of Example 3!");
}

// Implementing the Deref trait and deref coercion
impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn hello(name: &str) {
    println!("Example 4: Hello, {name}!");
}

fn example_4() {
    let m = MyBox::new(String::from("rust"));
    hello(&m); // deref coercion
    println!("End of Example 4!");
}

// we can also have the twin sister of Deref trait, DerefMut trait to override the *
// as mutable references
impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

fn add_world(s: &mut String) {
    s.push_str(", World!")
}

fn example_5() {
    let mut s = MyBox::new(String::from("Hello"));
    add_world(&mut s);
    hello(&s);
    // println!("Example 5: {}", *s);
    println!("End of Example 5!");
}
