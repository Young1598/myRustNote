enum Operation {
    SendMessage(String),
    ChangeName(String),
    InvalidCommand(String),
}

fn get_operation(input: &str) -> Operation {
    if !input.starts_with('/') {
        return Operation::SendMessage(input.to_string());
    }

    let (command, argument) = input.split_once(' ').unwrap_or((input, ""));

    if command == "/nick" && !argument.is_empty() {
        return Operation::ChangeName(argument.to_owned());
    }
    else {
        return Operation::InvalidCommand(command.to_owned());
    }
}

impl Operation {
    fn preview_example(&self) {
        match self {
            Operation::ChangeName(name) => {
                println!("Change nickname to \"{name}\"");
            },
            Operation::SendMessage(text) => {
                println!("Send message \"{text}\"");
            },
            Operation::InvalidCommand(command) => {
                println!("invalid command \"{command}\"");
            },
        }
    }
}

fn main() {
    for input in ["See you tomorrow", "/nick Lin Bei", "/join lobby"] {
        get_operation(input).preview_example();
    }

    // let input1 = String::from("See you tomorrow");
    // let input2 = String::from("/nick Lin Bei");
    // let input3 = String::from("/join lobby");

    // let input1 = get_operation(&input1);
    // let input2 = get_operation(&input2);
    // let input3 = get_operation(&input3);

    // input1.preview_example();
    // input2.preview_example();
    // input3.preview_example();
}
