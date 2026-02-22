// A banking systems program that allows users to create accounts, view balances, deposit and withdraw funds




use std::io::{self, Write};


#[derive(Debug)]
struct Account {
    id: usize,
    name: String,
    balance: f64,

}


fn main() {


    let mut accounts: Vec<Account> = Vec::new();
    let mut next_id: usize = 1;
    
    
    loop {
        
        println!("----------Banking system-----------");
        println!("1. Create Account");
        println!("2. View balance");
        println!("3. Deposit");
        println!("4. Whitdraw");
        println!("5. Exit");
        
        let choice: String = input("Entrer votre choix : ");
        match choice.as_str() {
            "1" => {
                let name = input("Enter the name : ");
                let amount = input("Enter the balance : ").parse::<f64>().unwrap_or(0.0);
                accounts.push(
                    Account {
                        id: next_id,
                        name,
                        balance: amount,
                    }
                );

                println!("Account added successfully with id {}", next_id);
                next_id += 1;
            },

            "2" => {
                let name: String = input("Enter the name to view their balance : ");
                let account = accounts.iter().find(|acc| acc.name == name);
  

                match account {
                    Some(acc) => println!("{} | Balance: {:.2}", acc.name, acc.balance),
                    None => println!("Account not found") 
                }
            },

            
            "3" => {
                let name: String = input("Enter the name of the bank's account : ");
                let amount: f64 = input("Enter the amount to deposit : ").parse::<f64>().unwrap_or(0.0);
                let mut account: Option<&mut Account> = accounts.iter_mut().find(|acc| acc.name == name);
    
                
                match account {
                    Some(acc) => {
                        let new_balance:f64 = acc.balance + amount;
                        acc.balance = new_balance;
                        
                        println!("{} | New balance : {:.2}", acc.name, acc.balance);
                    },
                    None => println!("Account not found")
                }
                
            },
            
            "4" => {
                let name: String = input("Enter the name of the bank's account : ");
                let amount: f64 = input("Enter the amount to whithdraw :").parse::<f64>().unwrap_or(0.0);
                let mut account: Option<&mut Account> = accounts.iter_mut().find(|acc| acc.name == name);
  

                match account {
                    Some(acc) => {
                        if acc.balance >= amount {
                            let new_balance =  acc.balance - amount;
                            acc.balance = new_balance;
                            println!("{} | New Balance : {:.2}", acc.name, acc.balance);
                        } else {
                            println!("Insufficient funds!");
                        }
                    },
                    None => println!("Account not found")
                }

            },
            "5" => {
                println!("Goodbye ! see you next time");
                return;
            },

            _ => println!("Invalid choice, please enter a number between 1 and 5")
    }


}

   }



fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut buf: String = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf.trim().to_string()
}