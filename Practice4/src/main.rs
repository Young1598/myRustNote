enum Operation {
    SendMessage(String),
    ChangeName(String),
    InvalidCommand(String),
}

fn get_operation(input: &String) -> Operation {
    // 这里不用expect话类型就不符合，有没有更好的写法
    if input.chars().nth(0).expect("Empty input") != '/' {
        return Operation::SendMessage(input.to_string())
    }

    // 这里有个问题，/nick不是无效指令，但是只有/nick是无效指令，因为后面至少还得跟上一个非空字符
    // 这里默认符合题目中的三种情况，这个题目的表述要改进一下
    // 防止/nickki这种被识别为nick
    if &input[0..6] == "/nick " {
        return Operation::ChangeName((&input[6..]).to_string());
    }
    else {
        let end = input.find(' ').expect("No space");
        return Operation::InvalidCommand((&input[..end]).to_string());
    }
}

impl Operation {
    fn preview_example(&self) {
        match self {
            Operation::ChangeName(text) => {
                println!("Change nickname to \"{text}\"");
            },
            Operation::SendMessage(text) => {
                println!("Send message \"{text}\"");
            },
            Operation::InvalidCommand(text) => {
                println!("invalid command \"{text}\"");
            }
        }
    }
}

fn main() {
    let input1 = String::from("See you tomorrow");
    let input2 = String::from("/nick Lin Bei");
    let input3 = String::from("/join lobby");

    let input1 = get_operation(&input1);
    let input2 = get_operation(&input2);
    let input3 = get_operation(&input3);

    input1.preview_example();
    input2.preview_example();
    input3.preview_example();
}
