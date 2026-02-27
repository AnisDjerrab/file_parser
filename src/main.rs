use colored::*;
use std::collections::VecDeque;
use std::fs::{self, File, read};
use std::io::Cursor;
use std::io::Seek;
use std::io::SeekFrom;
use std::io::{self, Read};
use std::io::{BufRead, BufReader, Error, Write};
use std::process;
use std::ptr::{null, replace};
fn main() {
    println!("Welcome to this file parser program!\nEnter 'help' to list avalaible commands.");
    let mut openedFiles: Vec<std::fs::File> = Vec::new();
    let mut namesVector: Vec<String> = Vec::new();
    loop {
        let mut message = String::new();
        print!("{}", ">> ".blue().bold());
        let _ = io::stdout().flush();
        io::stdin()
            .read_line(&mut message)
            .expect("critical error : failed to read line.");
        message = message.trim().to_string();
        let tokens: Vec<&str> = message.split(" ").collect();
        if tokens[0].to_ascii_lowercase() == "load" {
            for i in 1..tokens.len() {
                let file = File::open(tokens[i]);
                let file: std::fs::File = match file {
                    Ok(f) => {
                        println!("File '{}' succesfully opened.", tokens[i]);
                        f
                    }
                    Err(_) => {
                        println!(
                            "{}",
                            format!("Failed to open file '{}'. aborting.", tokens[i])
                                .red()
                                .bold()
                        );
                        process::exit(1);
                    }
                };
                openedFiles.push(file);
                namesVector.push(tokens[i].to_string());
            }
        } else if tokens[0].to_ascii_lowercase() == "unload" {
            if tokens.len() == 1 {
                println!("{}", format!("error : no file specified.").red().bold());
            } else {
                for i in 1..tokens.len() {
                    if let Some(index) = namesVector.iter().position(|x| x == &tokens[i]) {
                        namesVector.remove(index);
                        openedFiles.remove(index);
                        println!("File '{}' was succesfully unloaded.", tokens[i]);
                    } else {
                        println!(
                            "{}",
                            format!("File '{}' was never loaded.", tokens[i])
                                .red()
                                .bold()
                        );
                    }
                }
            }
        } else if tokens[0].to_ascii_lowercase() == "list" {
            if namesVector.len() == 0 {
                print!("There are no loaded files.");
            } else {
                print!("The loaded files are : ");
                for i in 0..namesVector.len() {
                    print!("'{}'", namesVector[i]);
                    if namesVector.len() - 1 != i {
                        print!(", ");
                    }
                }
            }
            println!("");
        } else if tokens[0].to_ascii_lowercase() == "read" {
            if tokens.len() == 1 {
                println!(
                    "{}",
                    "error : no file name provided. cannot proceed."
                        .red()
                        .bold()
                );
            } else if tokens.len() == 2
                && (tokens[1].to_ascii_lowercase() == "--all"
                    || tokens[1].to_ascii_lowercase() == "-a")
            {
                for i in 0..openedFiles.len() {
                    println!("-- reading file '{}' --", namesVector[i]);
                    read_file_content(&mut openedFiles, i);
                }
            } else {
                for i in 1..tokens.len() {
                    if let Some(index) = namesVector.iter().position(|x| x == &tokens[i]) {
                        read_file_content(&mut openedFiles, index);
                    } else {
                        println!(
                            "{}",
                            format!("File '{}' was never loaded.", tokens[i])
                                .red()
                                .bold()
                        );
                    }
                }
            }
        } else if tokens[0].to_ascii_lowercase() == "find" {
            let mut pattern: Vec<String> = Vec::new();
            let mut fileNames: Vec<String> = Vec::new();
            let mut inPattern = false;
            let mut inPath = false;
            let mut SearchAll = false;
            for i in 1..tokens.len() {
                if inPattern {
                    if tokens[i].to_ascii_lowercase() == "--file"
                        || tokens[i].to_ascii_lowercase() == "-f"
                    {
                        if (SearchAll) {
                            println!(
                                "{}",
                                "error : included both --all or -a option and --file."
                                    .red()
                                    .bold()
                            );
                            break;
                        }
                        inPath = true;
                        inPattern = false;
                    } else if tokens[i] == "--all" || tokens[i] == "-a" {
                        if (inPath || fileNames.len() > 0) {
                            println!(
                                "{}",
                                "error : included both --file or -f option and --all."
                                    .red()
                                    .bold()
                            );
                            break;
                        }
                        SearchAll = true;
                        fileNames = namesVector.clone();
                        inPattern = false;
                    } else {
                        pattern.push(tokens[i].to_string());
                    }
                } else if inPath {
                    if tokens[i].to_ascii_lowercase() == "--pattern"
                        || tokens[i].to_ascii_lowercase() == "-p"
                    {
                        if pattern.len() == 0 {
                            inPattern = true;
                        }
                    } else {
                        fileNames.push(tokens[i].to_string());
                    }
                } else if (tokens[i].to_ascii_lowercase() == "--pattern"
                    || tokens[i].to_ascii_lowercase() == "-p")
                    && pattern.len() == 0
                {
                    if (i == tokens.len() - 1) {
                        println!(
                            "{}",
                            format!("error : no pattern provided. cannot proceed.")
                                .red()
                                .bold()
                        );
                        break;
                    } else {
                        inPattern = true;
                    }
                } else if (tokens[i].to_ascii_lowercase() == "--all"
                    || tokens[i].to_ascii_lowercase() == "-a")
                    && fileNames.len() == 0
                {
                    SearchAll = true;
                    fileNames = namesVector.clone();
                } else if (tokens[i].to_ascii_lowercase() == "--file"
                    || tokens[i].to_ascii_lowercase() == "-f")
                    && fileNames.len() == 0
                {
                    if (i == tokens.len() - 1) {
                        println!(
                            "{}",
                            format!("error : no files provided. cannot proceed.")
                                .red()
                                .bold()
                        );
                        break;
                    } else {
                        inPath = true;
                    }
                }
            }
            if (pattern.len() > 0 && (fileNames.len() > 0 || SearchAll)) {
                findOccurenceLine(
                    &mut pattern,
                    &mut fileNames,
                    &mut openedFiles,
                    &mut namesVector,
                );
            } else {
                println!("{}", "error : invalid argument.".red().bold());
            }
        } else if tokens[0].to_ascii_lowercase() == "replace" {
            let mut pattern: Vec<String> = Vec::new();
            let mut fileNames: Vec<String> = Vec::new();
            let mut inPattern = false;
            let mut inPath = false;
            let mut inReplace = false;
            let mut SearchAll = false;
            let mut replacePattern: String = String::new();
            for i in 1..tokens.len() {
                if inPattern {
                    if tokens[i].to_ascii_lowercase() == "--file"
                        || tokens[i].to_ascii_lowercase() == "-f"
                    {
                        if (SearchAll) {
                            println!(
                                "{}",
                                "error : included both --all or -a option and --file."
                                    .red()
                                    .bold()
                            );
                            break;
                        }
                        inPath = true;
                        inPattern = false;
                    } else if tokens[i] == "--all" || tokens[i] == "-a" {
                        if (inPath || fileNames.len() > 0) {
                            println!(
                                "{}",
                                "error : included both --file or -f option and --all."
                                    .red()
                                    .bold()
                            );
                            break;
                        }
                        SearchAll = true;
                        fileNames = namesVector.clone();
                        inPattern = false;
                    } else if tokens[i] == "--replace" || tokens[i] == "-r" {
                        inPattern = false;
                        inReplace = true;
                    } else {
                        pattern.push(tokens[i].to_string());
                    }
                } else if inPath {
                    if tokens[i].to_ascii_lowercase() == "--pattern"
                        || tokens[i].to_ascii_lowercase() == "-p"
                    {
                        if pattern.len() == 0 {
                            inPattern = true;
                        } else {
                            pattern = Vec::new();
                        }
                    } else if tokens[i] == "--replace" || tokens[i] == "-r" {
                        inPattern = false;
                        inReplace = true;
                    } else {
                        fileNames.push(tokens[i].to_string());
                    }
                } else if inReplace {
                    replacePattern = tokens[i].to_string();
                    inReplace = false;
                } else if (tokens[i].to_ascii_lowercase() == "--pattern"
                    || tokens[i].to_ascii_lowercase() == "-p")
                    && pattern.len() == 0
                {
                    if (i == tokens.len() - 1) {
                        println!(
                            "{}",
                            format!("error : no pattern provided. cannot proceed.")
                                .red()
                                .bold()
                        );
                        break;
                    } else {
                        inPattern = true;
                    }
                } else if (tokens[i].to_ascii_lowercase() == "--all"
                    || tokens[i].to_ascii_lowercase() == "-a")
                    && fileNames.len() == 0
                {
                    SearchAll = true;
                    fileNames = namesVector.clone();
                } else if (tokens[i].to_ascii_lowercase() == "--file"
                    || tokens[i].to_ascii_lowercase() == "-f")
                    && fileNames.len() == 0
                {
                    if (i == tokens.len() - 1) {
                        println!(
                            "{}",
                            format!("error : no files provided. cannot proceed.")
                                .red()
                                .bold()
                        );
                        break;
                    } else {
                        inPath = true;
                    }
                } else if tokens[i] == "--replace" || tokens[i] == "-r" {
                    if replacePattern.len() > 0 {
                        println!(
                            "{}",
                            "error : cannot have two replace patterns.".red().bold()
                        );
                        replacePattern = "".to_string();
                        break;
                    } else {
                        inReplace = true;
                    }
                }
            }
            if (pattern.len() > 0 && (fileNames.len() > 0 || SearchAll) && replacePattern.len() > 0)
            {
                findAndReplacePattern(
                    &mut pattern,
                    &mut replacePattern,
                    &mut fileNames,
                    &mut openedFiles,
                    &mut namesVector,
                );
            } else {
                println!("{}", pattern.len());
                println!("{}", fileNames.len());
                println!("{}", replacePattern.len());
                println!("{}", "error : invalid argument.".red().bold());
            }
        } else if tokens[0].to_ascii_lowercase() == "quit"
            || tokens[0].to_ascii_lowercase() == "q"
            || tokens[0].to_ascii_lowercase() == "exit"
        {
            process::exit(0);
        } else if !(tokens[0] == "") {
            println!(
                "{}",
                format!("error :  unknown command : '{}'.", tokens[0])
                    .red()
                    .bold()
            );
        }
    }
}

fn read_file_content(Files: &mut Vec<std::fs::File>, index: usize) {
    let buffered = BufReader::new(&Files[index]);
    let mut line_number = 1;
    for line in buffered.lines() {
        let content = match line {
            Ok(s) => s,
            Err(_) => String::new(),
        };
        println!("{}  {}", format!("{}", line_number).green().bold(), content);
        line_number += 1;
    }
}

fn findOccurenceLine(
    pattern: &mut Vec<String>,
    fileNames: &mut Vec<String>,
    openedFiles: &mut Vec<std::fs::File>,
    namesVector: &mut Vec<String>,
) {
    for i in 0..fileNames.len() {
        println!("-- reading file '{}' --", namesVector[i]);
        let mut index = namesVector
            .iter()
            .position(|x| x == &namesVector[i])
            .unwrap();
        for o in 0..pattern.len() {
            openedFiles[index].seek(SeekFrom::Start(0)).unwrap();
            let mut buffered = BufReader::new(&openedFiles[index]);
            println!("-- searching for '{}' --", pattern[o]);
            let mut line_number = 1;
            for line in buffered.lines() {
                let mut content = match line {
                    Ok(s) => s,
                    Err(_) => String::new(),
                };
                let mut found: bool = false;
                loop {
                    if let Some(index) = content.find(&pattern[o]) {
                        if (found) {
                            let tmp = &content.as_str()[0..index];
                            print!("{}", tmp);
                        } else {
                            let tmp = &content.as_str()[0..index];
                            print!("{}  {}", format!("{}", line_number).green().bold(), tmp);
                        }
                        found = true;
                        let tmp = content.as_str()[index..index + pattern[0].len()].to_string();
                        print!("{}", format!("{}", tmp).bold());
                        content =
                            content.as_str()[index + pattern[o].len()..content.len()].to_string();
                    } else {
                        break;
                    }
                }
                if (found) {
                    println!("{}", content);
                }
                line_number = line_number + 1;
            }
        }
    }
}

fn findAndReplacePattern(
    pattern: &mut Vec<String>,
    replacingPattern: &mut String,
    fileNames: &mut Vec<String>,
    openedFiles: &mut Vec<std::fs::File>,
    namesVector: &mut Vec<String>,
) {
    for i in 0..fileNames.len() {
        let mut index = namesVector
            .iter()
            .position(|x| x == &namesVector[i])
            .unwrap();
        println!("-- reading file '{}' --", namesVector[index]);
        let mut ContentOfTheFile = match fs::read_to_string(&namesVector[index]) {
            Ok(s) => s,
            Err(_) => String::new(),
        };
        let mut ModifiedContent: bool = false;
        for o in 0..pattern.len() {
            println!("-- searching for '{}' --", pattern[o]);
            let mut line_number = 1;
            let mut modifiedFileBuffer = String::new();
            let mut buffered = Cursor::new(&ContentOfTheFile);
            for line in buffered.lines() {
                let mut content = match line {
                    Ok(s) => s,
                    Err(_) => String::new(),
                };
                let mut found: bool = false;
                loop {
                    if let Some(index) = content.find(&pattern[o]) {
                        ModifiedContent = true;
                        if (found) {
                            let tmp = &content.as_str()[0..index];
                            print!("{}", tmp);
                            modifiedFileBuffer.push_str(tmp);
                        } else {
                            let tmp = &content.as_str()[0..index];
                            print!("{}  {}", format!("{}", line_number).green().bold(), tmp);
                            modifiedFileBuffer.push_str(tmp);
                        }
                        found = true;
                        print!("{}", format!("{}", replacingPattern).bold());
                        modifiedFileBuffer.push_str(replacingPattern);
                        content =
                            content.as_str()[index + pattern[o].len()..content.len()].to_string();
                    } else {
                        if (!found) {
                            modifiedFileBuffer.push_str(&content.as_str()[index..content.len()]);
                        }
                        break;
                    }
                }
                if (found) {
                    modifiedFileBuffer.push_str(&content);
                    modifiedFileBuffer.push('\n');
                    println!("{}", content);
                } else {
                    modifiedFileBuffer.push('\n');
                }
                line_number = line_number + 1;
            }
            if !modifiedFileBuffer.is_empty() {
                modifiedFileBuffer.pop();
            }
            ContentOfTheFile = modifiedFileBuffer;
        }
        if ModifiedContent {
            openedFiles[index].set_len(0);
            fs::write(&namesVector[index], &ContentOfTheFile);
            println!("{} {} {}", "-- File modified : ", namesVector[index], " --");
        }
    }
}

fn parseString(input: &mut str) -> &mut str {
    let mut inDoubleQuotes: bool = false;
    let mut inSingleQuotes: bool = false;
    if input.len() > 0 {
        let c = match input.chars().nth(0) {
            Some(c) => c,
            None => ' ',
        };
        if c == '"' || c == '"' {
            if c == '\'' {
                inSingleQuotes = true;
            } else if c == '"' {
                inDoubleQuotes = true;
            }
        } else {
            return input;
        }
    }

    return input;
}
