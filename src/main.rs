#![allow(unused_variables)]
#![allow(dead_code)]
fn main() {
    // the problem is that for using the string in sequential calling function we should return it
    let mut current_meal = String::new();
    current_meal = add_flour(current_meal);
    show_my_meal(&current_meal);
    // we need to pass mutable reference since the type is mutable reference
    add_flour_reference(&mut current_meal);
    println!("{current_meal}");

    // we can use any immutable reference as we want
    // but for mutable reference there is a challenge that may one reference effect on another, so the reference may broke and not point to the correct data address that we talk later about
    let mut car = String::from("Red");
    let ref1 = &mut car;
    // this is ok because the ref2 know that the all happened mutation before it reference and if we do it after ref2 we get error
    ref1.push_str("Dool");
    let ref2 = &car;
    // rust have feature name lifetime tha means a reference can become invalid before end of the scope
    // just like ref1 that if we don't use it in any place it removed it at that line
    // the mutable reference cant be coexistent
    println!("{ref2}");

    // ownership with immutable reference and mutable reference
    let mut coffee = String::from("Espresso");
    let a = &mut coffee;
    // the mutable reference implement copy trait and it's a full copy
    // the ownership goes to the b from a if the a is mutable reference
    let b = a; // let b = &coffee;
    //  the mutable reference doesn't implement the copy trait because if we have that we have two mutable reference that can change the reference at same time

    println!("{b}");

    // dangling reference is a pointer to a memory address that has been deallocated (unreliable reference)
    create_city();

    // ownership with arrays and tuple (collection types)
    // the registrations is the owner of the values (3 elements)
    let registrations = [true, false, true];
    // this is copy trait because the boolean have the copy trait
    let first = registrations[0];
    println!("{first} and {registrations:?}");

    let languages = [String::from("Rust"), String::from("JS")];
    // we can't copy the first value the first variable because it doesn't have copy trait and also it should move teh ownership to teh first variable that i weird
    // so we can make a clone of it and we have duplicate data in memory
    // or we can borrow reference of it
    // let first = languages[0].clone();
    let first = &languages[0];
    println!("{first} , {languages:?}");

    // for the tuple it's gonna be exact same
    let registrations = (true, false, true);
    // this is copy trait because the boolean have the copy trait
    let first = registrations.0;
    println!("{first} and {registrations:?}");

    let languages = (String::from("Rust"), String::from("JS"));
    // we can't copy the first value the first variable because it doesn't have copy trait and also it should move teh ownership to teh first variable that i weird
    // so we can make a clone of it and we have duplicate data in memory
    // or we can borrow reference of it
    // let first = languages.0.clone();
    let first = &languages.0;
    println!("{first} , {languages:?}");
}

fn add_flour(mut meal: String) -> String {
    meal.push_str("Add flour");
    meal
}

// we get address of the string instead of actual String, this is immutable address
// we can't do any modification
fn show_my_meal(meal: &String) {
    println!("Meal steps: {meal}");
}

// now with mutable address we borrow the reference not moving the ownership
// meal: String -> it's takes ownership without modification
// mut meal: String -> it's takes ownership with modification
// mut meal: &String -> it's borrow the reference without modification
// meal: &mut String -> it's borrow the reference with modification
fn add_flour_reference(meal: &mut String) {
    meal.push_str("Add flour");
}

// the retuning of the reference is a dangling reference
// because the the scope of the city is the function and when the functions end
// the city deallocated and the reference is dangling reference that useless that is pointed to somewhere
// that it doesn't exist
fn create_city() -> String {
    let city = String::from("Tehran");

    // &city
    city
}
