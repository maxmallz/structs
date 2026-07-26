use std::{print, println};

struct User  {
    email: String,
    username: String,
    sign_in_count: u64,
    active: bool
}

#[derive(Debug)]
struct Rectangle {
    width: u64,
    height: u64
}

impl Rectangle {
    fn area(&self) -> u64 {
        return self.width * self.height;
    }

    fn can_contain(&self, other_rect: &Rectangle) -> bool {
        return self.width > other_rect.width && self.height > other_rect.height;
    }
}

impl Rectangle {
    fn square(width: u64) -> u64 {
        return width * width
    }

    fn make_square(width: u64) -> Rectangle {
        Rectangle { width, height: width }
    }
}
// In Structs, METHODS are passed with (&self, ...) whereas associated function do not
fn main() {
    println!("Hello, world!");

    let mut super_user = User {
        username: String::from("maxmallz"),
        email: String::from("mmirogbele@gmail.com"),
        sign_in_count: 1,
        active: true
    };

    let old_name = super_user.username;
    super_user.username = String::from("maxmallz007");

    let mut admin_user = build_user(String::from("max_admin"), String::from("max_admin_01@admin.com"));
    let old_admin_usernam = admin_user.username;

    admin_user.username = String::from("new_admin_username");


    let admin_user_02 = User {
        username: String::from("admin_user_02"),
        email: String::from("admin_user_02@admin.com"),
        ..admin_user
    };

    let rect = &Rectangle { width: 45, height: 45 };
    let rect2 = &Rectangle { width: 48, height: 45 };
    let rect3 = &Rectangle { width: 40, height: 40 };
    println!("Area of rectangle {:#?} is {}", rect, area(rect));
    println!("Area of rectangle using method syntax {:#?} is {}", rect, rect.area());
    println!("Can rectangle {:?} contain rectangle {:?} -> {}", &rect, rect3, rect.can_contain(rect3));
    println!("A square created from one side of a rectangle {:?} is {:?}", rect2, Rectangle::make_square(rect2.height));



}

fn build_user(username: String, email: String) -> User {
    return User {
        email,
        username,
        sign_in_count: 1,
        active: true
    }
}


fn area(rect: &Rectangle) -> u64 {
    return rect.height * rect.width;
}

// fn area(height: u64, width: u64) -> u64 {
//     let value =  height * width;
//     return value;
// }

