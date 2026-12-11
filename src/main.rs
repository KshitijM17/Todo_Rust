use std::env;
use std::fs;

fn main() {
    // Collect command-line arguments (skip arg 0, which is the program name)
    let args: Vec<String> = env::args().skip(1).collect();
    let file_name = "tasks.txt";

    // Lists to hold task data in memory
    let mut titles: Vec<String> = Vec::new();
    let mut done: Vec<bool> = Vec::new();
    let mut due_dates: Vec<String> = Vec::new();
    let mut repeats: Vec<String> = Vec::new();

    // 1. Load existing tasks if the file already exists
    if let Ok(content) = fs::read_to_string(file_name) {
        for line in content.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() == 4 {
                done.push(parts[0] == "1");
                titles.push(parts[1].to_string());
                due_dates.push(parts[2].to_string());
                repeats.push(parts[3].to_string());
            }
        }
    }

    // 2. If no command was given, just print the list
    if args.is_empty() {
        print_list(&titles, &done, &due_dates, &repeats);
        return;
    }

    let command = args[0].as_str();

    // 3. Handle commands
    if command == "add" {
        if args.len() < 2 {
            println!("Please type a task name. Example: todo_beginner add milk");
            return;
        }

        let mut title_words: Vec<String> = Vec::new();
        let mut due = String::from("none");
        let mut repeat = String::from("none");

        let mut i: usize = 2; 
        while i < args.len() {
            if args[i] == "--due" && i + 1 < args.len() {
                due = args[i + 1].clone();
                i += 2;
            } else if args[i] == "--repeat" && i + 1 < args.len() {
                repeat = args[i + 1].clone();
                i += 2;
            } else {
                title_words.push(args[i].clone());
                i += 1;
            }
        }

        let title = title_words.join(" ");
        if title.is_empty() {
            println!("Task name cannot be empty.");
            return;
        }

        titles.push(title);
        done.push(false);
        due_dates.push(due);
        repeats.push(repeat);

        save_list(file_name, &titles, &done, &due_dates, &repeats);
        print_list(&titles, &done, &due_dates, &repeats);
    } else if command == "done" {
        for arg in &args[1..] {
            // Convert text like "2" into a number
            match arg.parse::<usize>() {
                Ok(num) if num >= 1 && num <= titles.len() => {
                    let index = num - 1; // list starts at 1, Vec starts at 0
                    if repeats[index] != "none" {
                        due_dates[index] = next_date_text(&due_dates[index], &repeats[index]);
                        done[index] = false;
                    } else {
                        done[index] = true;
                    }
                }
                _ => println!("Invalid task number: {}", arg),
            }
        }

        save_list(file_name, &titles, &done, &due_dates, &repeats);
        print_list(&titles, &done, &due_dates, &repeats);
    } else if command == "tbd" {
        for arg in &args[1..] {
            match arg.parse::<usize>() {
                Ok(num) if num >= 1 && num <= titles.len() => {
                    done[num - 1] = false;
                }
                _ => println!("Invalid task number: {}", arg),
            }
        }

        save_list(file_name, &titles, &done, &due_dates, &repeats);
        print_list(&titles, &done, &due_dates, &repeats);
    } else if command == "rm" {
        // Collect valid indexes first
        let mut indexes_to_remove: Vec<usize> = Vec::new();
        for arg in &args[1..] {
            match arg.parse::<usize>() {
                Ok(num) if num >= 1 && num <= titles.len() => {
                    indexes_to_remove.push(num - 1);
                }
                _ => println!("Invalid task number: {}", arg),
            }
        }

        // Sort largest to smallest so removing one does not shift others
        indexes_to_remove.sort();
        indexes_to_remove.reverse();

        for idx in indexes_to_remove {
            titles.remove(idx);
            done.remove(idx);
            due_dates.remove(idx);
            repeats.remove(idx);
        }

        save_list(file_name, &titles, &done, &due_dates, &repeats);
        print_list(&titles, &done, &due_dates, &repeats);
    } else {
        println!("Unknown command '{}'. Try: add, done, tbd, rm", command);
    }
}

fn print_list(
    titles: &[String],
    done: &[bool],
    due_dates: &[String],
    repeats: &[String],
) {
    if titles.is_empty() {
        println!("No tasks yet.");
        return;
    }

    for i in 0..titles.len() {
        let mark = if done[i] { "✓" } else { "☐" };
        let mut extras = String::new();

        if due_dates[i] != "none" {
            extras.push_str(&format!(" (due: {})", due_dates[i]));
        }
        if repeats[i] != "none" {
            extras.push_str(&format!(" (repeats: {})", repeats[i]));
        }

        println!("{}. {} {}{}", i + 1, mark, titles[i], extras);
    }
}

fn save_list(
    file_name: &str,
    titles: &[String],
    done: &[bool],
    due_dates: &[String],
    repeats: &[String],
) {
    let mut output = String::new();

    for i in 0..titles.len() {
        let flag = if done[i] { "1" } else { "0" };
        let line = format!("{}|{}|{}|{}\n", flag, titles[i], due_dates[i], repeats[i]);
        output.push_str(&line);
    }

    // If saving fails, print a message instead of crashing silently
    if let Err(err) = fs::write(file_name, output) {
        println!("Could not save tasks: {}", err);
    }
}

// Simple day math for repeating tasks (30-day month for simplicity)
fn next_date_text(current_due: &str, repeat_type: &str) -> String {
    let days_to_add = if repeat_type == "daily" {
        1
    } else if repeat_type == "weekly" {
        7
    } else {
        30
    };

    let parts: Vec<&str> = current_due.split('-').collect();
    if parts.len() == 3 {
        if let (Ok(year), Ok(month), Ok(day)) = (
            parts[0].parse::<i32>(),
            parts[1].parse::<i32>(),
            parts[2].parse::<i32>(),
        ) {
            let mut new_day = day + days_to_add;
            let mut new_month = month;
            let mut new_year = year;

            while new_day > 30 {
                new_day -= 30;
                new_month += 1;
            }
            while new_month > 12 {
                new_month -= 12;
                new_year += 1;
            }

            return format!("{:04}-{:02}-{:02}", new_year, new_month, new_day);
        }
    }

    // Fallback if no due date was set yet
    format!("+{}d", days_to_add)
}