fn main() {
    let mut list = String::from("");
    // let step1 = String::from("Search information");
    // let step2 = String::from("Write outline");
    let step1 = "Search information";
    let step2 = "Write outline";

    append_step(&mut list, &step1);
    append_step(&mut list, &step2);
    println!("{list}");
}

fn append_step(list: &mut String, step: &str) {
    if !list.is_empty() {list.push_str("\n");}
    list.push_str("[Finished] ");
    list.push_str(&step);
}