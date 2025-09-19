use rand::prelude::*;
use std::io;
use std::collections::HashMap;
use colored::Colorize;
use serde::{Serialize, Deserialize};
use std::path::Path;
use figlet_rs::FIGfont;

fn print_banner(){
    let standard_font = FIGfont::standard().unwrap();
    let figure = standard_font.convert("Guess the number!");
    if let Some(figure) = figure {
        println!("{}", figure);
    }
}

fn print_trophy() {
    let trophy = r#"
       ___________
      '._==_==_=_.'
      .-\:      /-.
     | (|:.     |) |
      '-|:.     |-'
        \::.    /
         '::. .'
           ) (
         _.' '._
        `"""""""`
    "#;
    println!("{}", trophy.yellow());
}

#[derive(Serialize, Deserialize)]
struct PlayerStats {
    score: u32,
    games_played: u32
}
fn number_gen() -> u8{
    let mut rng = rand::rng();
    let random_number: u8 = rng.random();
    random_number
}

fn print_scoreboard(scoreboard: &HashMap<String, PlayerStats>){
    for (name, stats) in scoreboard {
        println!("{}", format!("Player: {} | Score: {} | Games Played: {}", name, stats.score, stats.games_played).blue().bold());
    }
}

fn reset_stats(path: &str) {
    std::fs::write(path, "{}").expect("Failed to reset scoreboard");
    println!("{}", "Scoreboard reset!".red().bold());
}

fn play_game(scoreboard: &mut HashMap<String, PlayerStats>, path: &str) {
    print_banner();
    let number = number_gen();
    let mut attempts = 0;
    let mut nickname = String::new();
    println!("Enter your name:");
    io::stdin().read_line(&mut nickname).expect("Failed to read line");
    let nickname = nickname.trim();
    let entry = scoreboard.entry(nickname.to_string().clone()).or_insert(PlayerStats { score: 0, games_played: 0 });
    loop {
        attempts += 1;
        //entry.score = attempts;
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        match input.trim().parse::<u8>() {
        Ok(user_number) => {
            if user_number == number {
                print_trophy();
                println!("{}", format!("You guessed correct with {} attempts", attempts).green());
                if entry.score == 0 || attempts < entry.score {
                    entry.score = attempts;
                } 
                entry.games_played += 1;
                let json = serde_json::to_string_pretty(&scoreboard).unwrap();
                std::fs::write("scoreboard.json", json).unwrap();
                print_scoreboard(&scoreboard);
                break;
            } else if user_number < number{
                println!("{}", "Too low, try again.".red());
            } else if user_number > number {
                println!("{}", "Too high, try again.".red());
            }
        }
        Err(_) => println!("Thats not a valid number!"),
        }
    }
}

fn main() {
    let path = "scoreboard.json";
    if !Path::new(path).exists() {
        std::fs::write(path, "{}").expect("Failed to create scoreboard file");
    }
    let data = std::fs::read_to_string("scoreboard.json").unwrap();
    let mut scoreboard: HashMap<String, PlayerStats> = serde_json::from_str(&data).unwrap();

    loop {
        println!("\n{}", "===== MENU =====".bold().cyan()); 
        println!("1. Start Game");
        println!("2. View Scoreboard");
        println!("3. Reset Scoreboard");
        println!("4. Exit");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => play_game(&mut scoreboard, path),
            "2" => print_scoreboard(&scoreboard),
            "3" => {reset_stats(path);
                    scoreboard.clear();
                }
            "4" => {
                println!("{}", "Goodbye".yellow());
                break;
            }
            _ => println!("{}", "invalid choice, try again".red()),

        }
    }
}