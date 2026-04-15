use std::io;

fn main() {
    println!("Welcome to Rock Paper Scissor ✂️");

    loop {
        println!("Please enter your choice: ");

        let user_choice = get_user_input();

        if user_choice == "quit" {
            print!("Quitting... ");
            println!("Thanks for playing!");
            break;
        }

        let computer_choice = get_system_input();

        println!("Computer choice: {}", computer_choice);

        match determine_winner(&user_choice, &computer_choice) {
            GameResult::Winner => println!("You win! 🏆"),
            GameResult::Looser => println!("You lose! 😢"),
            GameResult::Draw => println!("You draw! 🤝")
        }

    }

}

fn get_user_input() -> String {
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input).expect("Failed to read line");
    let user_input = user_input.trim().to_lowercase();

    match user_input.as_str() {
        "rock"| "paper"| "scissor" | "quit" => user_input,
        _ => {
            println!("Please enter a valid choice.");
            get_user_input()
        }
    }
}

fn get_system_input() -> String {
    let system_input = ["Rock", "Paper", "Scissor"];

    system_input[rand::random_range(0..system_input.len())].to_string().to_lowercase()
}

enum GameResult {
    Winner,
    Draw,
    Looser,
}

fn determine_winner(user: &str, computer: &str) -> GameResult {
    match (user, computer) {
        ("rock", "paper") => GameResult::Winner,
        ("paper", "rock") => GameResult::Winner,
        ("scissor", "paper") => GameResult::Winner,
        (a, b) if a == b => GameResult::Draw,
        _ => GameResult::Looser
    }
}