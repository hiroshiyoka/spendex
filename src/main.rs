use cursive::views::{Dialog, EditView, ListView};
use cursive::{Cursive, CursiveExt};
use cursive::traits::{Nameable, Resizable};
use std::sync::{Arc, Mutex};
use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
enum Category {
    Eat,
    Transport,
    Entertainment,
    Bills,
    Other
}

impl Category {
    fn from_str(input: &str) -> Category {
        match input.to_lowercase().as_str() {
            "eat" => Category::Eat,
            "transport" => Category::Transport,
            "entertainment" => Category::Entertainment,
            "bills" => Category::Bills,
            _ => Category::Other,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Transaction {
    id: u32,
    description: String,
    amount: f64,
    category: Category,
    date: String,
}

const FILE_PATH: &str = "tracker.json";

fn save_expense_to_file(transactions: &Vec<Transaction>) -> io::Result<()> {
    let file: File = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(FILE_PATH)?;

    serde_json::to_writer(file, transactions)?;
    Ok(())
}

fn load_transactions_from_file() -> Vec<Transaction> {
    if let Ok(mut file) = File::open(FILE_PATH) {
        let mut data = String::new();

        if file.read_to_string(&mut data).is_ok() {
            if let Ok(transactions) = serde_json::from_str::<Vec<Transaction>>(&data) {
                return transactions;
            }
        }
    }
    Vec::new()
}

fn main() {
    let mut siv = Cursive::default();
    let transactions = Arc::new(Mutex::new(load_transactions_from_file()));

    siv.add_layer(
        Dialog::new()
            .title("Expense Tracker Management")
            .content(ListView::new()
                .child("Category (Eat, Transport, Bills):", EditView::new().with_name("category"))
                .child("Description:", EditView::new().with_name("description"))
                .child("Amount:", EditView::new().with_name("amount"))
                .child("Date (YYYY-MM-DD):", EditView::new().with_name("date"))
        )
        .button("Save", {
            let transactions_clone = Arc::clone(&transactions);
            move |s| {
                let category_str = s
                    .call_on_name("category", |view: &mut EditView| {
                        view.get_content()
                    })
                    .unwrap()
                    .to_string();

                let description = s
                    .call_on_name("description", |view: &mut EditView| {
                        view.get_content()
                    })
                    .unwrap()
                    .to_string();

                let amount = s
                    .call_on_name("amount", |view: &mut EditView| {
                        view.get_content()
                    })
                    .unwrap()
                    .parse::<f64>()
                    .unwrap_or(0.0);

                let date = s
                    .call_on_name("date", |view: &mut EditView| {
                        view.get_content()
                    })
                    .unwrap()
                    .to_string();

                if category_str.is_empty() {
                    s.add_layer(Dialog::info("Error: Please enter a Category!"));
                    return;
                }
                
                if description.is_empty() {
                    s.add_layer(Dialog::info("Error: Please enter a Description!"));
                    return;
                }
                
                if amount <= 0.0 {
                    s.add_layer(Dialog::info("Error: Please enter a valid Amount!"));
                    return;
                }
                
                if date.is_empty() {
                    s.add_layer(Dialog::info("Error: Please enter a Date!"));
                    return;
                }

                let category_enum = Category::from_str(&category_str);

                let mut transaction_guard = transactions_clone.lock().unwrap();
                let new_id = transaction_guard.iter().map(|t| t.id).max().unwrap_or(0) + 1;

                let transaction = Transaction {
                    id: new_id,
                    description: description,
                    amount: amount,
                    category: category_enum,
                    date: date
                };

                transaction_guard.push(transaction);

                match save_expense_to_file(&transaction_guard) {
                    Ok(_) => {
                        s.add_layer(Dialog::info("Transaction saved successfully!"));
                        s.call_on_name("description", |v: &mut EditView| v.set_content(""));
                        s.call_on_name("amount", |v: &mut EditView| v.set_content(""));
                    },
                    Err(e) => s.add_layer(Dialog::info(format!("Error: {}", e))),
                }
            }
        })
        .button("Show All", {
            let transactions = Arc::clone(&transactions);
            move |s| {
                let transaction_store = transactions.lock().unwrap();
                let mut output = String::new();

                for t in transaction_store.iter() {
                    output.push_str(&format!(
                        "[ID: {}] Date: {} | {:?} | {} | Rp {}\n",
                        t.id, t.date, t.category, t.description, t.amount
                    ));
                }

                if output.is_empty() {
                    output = "No transactions recorded.".to_string();
                }

                s.add_layer(Dialog::info(output));
            }
        })
        .button("Delete by ID", {
            let transactions_clone = Arc::clone(&transactions);
            move |s| {
                let id_input = EditView::new().with_name("delete_id").min_width(10);
                s.add_layer(Dialog::new()
                    .title("Delete Transaction")
                    .content(ListView::new()
                        .child("Enter Transaction ID to delete:", id_input)
                    )
                    .button("Confirm", {
                        let transactions_clone = Arc::clone(&transactions_clone);
                        move |s| {
                            let id_str = s.call_on_name("delete_id", |view: &mut EditView| view.get_content()).unwrap().to_string();
                            
                            s.pop_layer(); 

                            if let Ok(target_id) = id_str.parse::<u32>() {
                                let mut transaction_guard = transactions_clone.lock().unwrap();
                                
                                let position = transaction_guard.iter().position(|t| t.id == target_id);

                                if let Some(index) = position {
                                    transaction_guard.remove(index);
                                    
                                    if let Err(e) = save_expense_to_file(&transaction_guard) {
                                        s.add_layer(Dialog::info(format!("Error saving file: {}", e)));
                                    } else {
                                        s.add_layer(Dialog::info(format!("Success: Transaction ID {} deleted.", target_id)));
                                    }
                                } else {
                                    s.add_layer(Dialog::info("Error: ID not found!"));
                                }
                            } else {
                                s.add_layer(Dialog::info("Error: ID must be a number!"));
                            }
                        }
                    })
                    .button("Cancel", |s| {
                        s.pop_layer();
                    })
                )
            }
        })
        .button("Quit", |s| s.quit()),
    );

    siv.run();
}
