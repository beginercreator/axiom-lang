// src/main.rs

mod lexer;
mod ast;
mod parser;
mod tensor;
mod evaluator;
mod gui;
mod web;

use std::env;
use std::fs;
use std::process;
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::Duration;

use notify::{Watcher, RecursiveMode, Config, event::{EventKind, ModifyKind, DataChange}};
use lexer::Lexer;
use parser::Parser;
use evaluator::Evaluator;

fn run_script(file_path: &str) {
    let code_ax = match fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("❌ Error File System: Gagal membaca file '{}': {}", file_path, err);
            return;
        }
    };

    let mut lexer = Lexer::new(&code_ax);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);
    let program = match parser.parse_program() {
        Ok(ast) => ast,
        Err(err) => {
            eprintln!("❌ Parsing Error: {}", err);
            return;
        }
    };

    let mut evaluator = Evaluator::new();
    for stmt in program {
        if let Err(err) = evaluator.eval_statement(stmt) {
            eprintln!("{}", err);
            return;
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("⚡ AXIOM LANGUAGE ENGINE (v0.6 Production Ready) ⚡");
        println!("Penggunaan:");
        println!("  axiom run <file.ax>        (Jalan dengan Auto Hot-Reload aktif!)");
        process::exit(1);
    }

    let file_path = if args[1] == "run" {
        if args.len() < 3 {
            eprintln!("❌ Error: Sebutkan nama file .ax yang ingin dijalankan!");
            process::exit(1);
        }
        &args[2]
    } else {
        &args[1]
    };

    println!("🔥 [AXIOM ENGINE ACTIVE] Memantau file '{}' (Auto-Reload on Save)...\n", file_path);
    
    // Jalankan skrip pertama kali
    run_script(file_path);

    // Setup File Watcher
    let (tx, rx) = channel();
    let mut watcher = match notify::RecommendedWatcher::new(tx, Config::default()) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("❌ Error Watcher: {:?}", e);
            process::exit(1);
        }
    };

    if let Err(e) = watcher.watch(Path::new(file_path), RecursiveMode::NonRecursive) {
        eprintln!("❌ Gagal memantau file: {:?}", e);
        process::exit(1);
    }

    let mut last_reload = std::time::Instant::now();

    // Loop pemantau perubahan file (.ax)
    loop {
        match rx.recv() {
            Ok(Ok(event)) => {
                let is_save_event = match event.kind {
                    EventKind::Modify(ModifyKind::Data(DataChange::Content)) => true,
                    EventKind::Modify(ModifyKind::Any) => true,
                    _ => false,
                };

                if is_save_event {
                    if last_reload.elapsed() < Duration::from_millis(300) {
                        continue;
                    }
                    last_reload = std::time::Instant::now();

                    std::thread::sleep(Duration::from_millis(150));

                    print!("{esc}[2J{esc}[1;1H", esc = 27 as char);
                    println!("🔄 [FILE SAVED] Reloading Axiom Script: '{}'...\n", file_path);
                    
                    run_script(file_path);
                }
            }
            Ok(Err(e)) => eprintln!("❌ Watch error: {:?}", e),
            _ => {}
        }
    }
}