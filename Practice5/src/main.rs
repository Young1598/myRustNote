fn get_config(text: &str) -> Option<&str> {
    if !text.contains('=') {return None};
    Some(&text[(text.find('=').unwrap() + 1)..])
}

fn main() {
    for text in ["WELCOME", "WELCOME=", "WELCOME=Hi!"] {
        println!("{:?}", get_config(text));
    }
}