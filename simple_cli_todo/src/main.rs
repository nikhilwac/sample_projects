use std::fs::OpenOptions;
// use std::io::{self, BufRead, BufReader, Write};

use std::io::{self, Write};

struct Task {
    text: String,
}

fn main() {
    loop {
        println!("1. Add Task");
        println!("2. View Tasks");
        println!("3. Exit");

        let choice = read_input("Choose an Option: ");
        println!("You selected: {}", choice.trim());
        match choice.trim() {
            "1" => add_task(),
            "2" => println!("View Tasks selected"),
            "3" => {
                println!("GoodBye!");
                break;
            }
            _ => println!("Invalid Option, Please try again."),
        }
    }
}

// fn read_input(prompt: &str) -> String {
//     print!("{}", prompt);

//     io::stdout().flush().unwrap();

//     let mut input = String::new();

//     io::stdin().read_line(&mut input).unwrap();
//     input
// }

// fn add_task() {
//     let task_text = read_input("Enter task: ");

//     let mut file = OpenOptions::new()
//         .append(true)
//         .create(true)
//         .open("tasks.txt")
//         .expect("Couldnot open file");

//     writeln!(file, "{}", task_text.trim()).expect("Could not write to file");

//     println!("Task added successfully!");
// }

// fn show_tasks() {
//     let file = OpenOptions::new()
//         .read(true)
//         .create(true)
//         .open("tasks.txt")
//         .expect("Could not open file");
//     let reader = BufReader::new(file);

//     println!("\n Your tasks:");

//     for (i, line) in reader.lines().enumerate() {
//         let line = line.expect("Could not read line");
//         println!("{}. {}", i + 1, line)
//     }
// }

fn read_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input
}

fn add_task() {
    let task_text = read_input("Enter task: ");
    let mut file = OpenOptions::new().append(true).create(true).open("tasks.txt").expect("Could not open file");
    writeln!(file, "{}", task_text.trim()).expect("Could not write to file");
}
