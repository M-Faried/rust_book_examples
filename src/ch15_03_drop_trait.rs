pub fn ch15_03_drop_trait() {
    println!("\nch15_03_drop_trait");
    example_1();
    example_2();
}

struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomSmartPointer with data '{}' !", self.data);
    }
}

fn example_1() {
    let _c = CustomSmartPointer {
        data: String::from("my stuff"),
    };

    let _d = CustomSmartPointer {
        data: String::from("other stuff"),
    };

    println!("CustomSmartPointers created. End of Example 1!");
}

fn example_2() {
    let c = CustomSmartPointer {
        data: String::from("some data"),
    };

    println!("CustomSmartPointer created");
    // c.drop();// won't work
    std::mem::drop(c);
    println!("CustomSmartPointer dropped before the end of main.");
    // println!("C data is {}", &c.data); // won't work, borrow of moved value
    println!("End of Example 2!");
}
