#[derive(Debug)]
struct Role {
    name: String,
    task_description: String,
    player_count: u8,
}

impl Role {
    fn new(name: String, task_description: String, player_count: u8) -> Self {
        Self {
            name,
            task_description,
            player_count,
        }
    }
}

fn main() {
    let shieldbearer = Role::new(
        String::from("Shieldbearer"),
        String::from("Picks up the shield and cleanses the debuff."),
        1,
    );
    println!("{shieldbearer:#?}");

    let oracle_clearer = Role::new(
        String::from("Oracle Clearer"),
        String::from("Clear the oracles."),
        2,
    );
    println!("Name: {}", oracle_clearer.name);
}
