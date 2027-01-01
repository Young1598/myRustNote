fn main() {
    let text = String::from("[scheduler-worker] [WARN] Queue full");
    println!("{}", get_service(&text));
}

fn get_service(text: &String) -> &str {
    let end = text.find(']').expect("Missing closing bracket");
    &text[1..end]
}

// fn get_service(text: &String) -> &str {
//     let bytes = text.as_bytes();
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b']' {
//             return &text[1..i];
//         }
//     }
//     unreachable!("Valid log lines must contain ']'");
// }