use std::io;
use std::collections::HashMap;

struct KvStore {
    data: HashMap<String, String>,
}

impl KvStore {
    fn new() -> KvStore {                          // added "new"
        KvStore {
            data: HashMap::new(),
        }
    }

    fn set(&mut self, key: String, value: String) {   // moved inside impl
        self.data.insert(key, value);
    }

    fn update(&mut self, key: String, value: String) {
        if self.data.contains_key(&key) {
            self.data.insert(key, value);
        } else {
            println!("Key not found.");
        }
    }

    fn delete(&mut self, key: &str) {
        if self.data.remove(key).is_none() {
            println!("Key not found.");
        }
    }

    fn display(&self) {
        if self.data.is_empty() {
            println!("Store is empty.");
        } else {
            for (k, v) in &self.data {
                println!("{} => {}", k, v);
            }
        }
    }
}

fn main() {
    let mut store = KvStore::new();
    loop {
        println!("\nType 1 to set a key-value pair");
        println!("Type 2 to update a key-value pair");
        println!("Type 3 to delete a key-value pair");
        println!("Type 4 to display all pairs");
        println!("Type 0 to quit");

        match input_number() {
            0 => break,
            1 => {
                let key = prompt("Enter key: ");
                let value = prompt("Enter value: ");
                store.set(key, value);
                println!("Set successfully.");
            }
            2 => {
                let key = prompt("Enter key to update: ");
                let value = prompt("Enter new value: ");
                store.update(key, value);
            }
            3 => {
                let key = prompt("Enter key to delete: ");
                store.delete(&key);
            }
            4 => store.display(),
            _ => println!("Invalid option."),
        }
    }
}

fn input_number() -> i32 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().parse().unwrap_or(-1)
}

fn prompt(message: &str) -> String {
    print!("{}", message);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().to_string()
}