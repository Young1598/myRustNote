#[derive(Debug)]
struct User {
    id: u32,
    name: String,
}

impl User {
    fn name(&self) -> &str {
        &(*self).name
    }

    fn rename(&mut self, new_name: &String) {
        if new_name.trim().is_empty() {return}
        (*self).name = new_name.trim().to_string();
    }
}

fn main() {
    let mut user1 = User {
        id: 42,
        name: String::from("Lin"),
    };

    println!("{}", user1.name());

    let mut name = String::from("  Lin Bei  ");
    user1.rename(&name);
    dbg!(&name);
    dbg!(&user1.id);
    println!("{}", user1.name());

    name.clear();
    dbg!(&name);
    dbg!(&user1.id);
    println!("{}", user1.name());

    name = String::from("Hello");
    dbg!(&user1.id);
    dbg!(&name);
    println!("{}", user1.name());
}