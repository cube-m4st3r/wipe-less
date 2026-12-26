#[derive(Debug)]
struct Role {
    name: String,
    task_description: String,
    player_count: u8,
    team: Option<String>,
}

impl Role {
    fn new(name: String, task_description: String, player_count: u8, team: Option<String>) -> Self {
        Self {
            name,
            task_description,
            player_count,
            team,
        }
    }
}

fn main() {
    let shieldbearer = Role::new(
        String::from("Shieldbearer"),
        String::from("Picks up the shield and cleanses the debuff."),
        1,
        Some(String::from("Inside")),
    );
    println!("{shieldbearer:#?}");

    let oracle_clearer = Role::new(
        String::from("Oracle Clearer"),
        String::from("Clear the oracles."),
        2,
        Some(String::from("Inside")),
    );
    println!("{oracle_clearer:#?}");

    let conflux_defender = Role::new(
        String::from("Conflux Defender"),
        String::from("Defend confluxes & clear ads."),
        6,
        None,
    );
    println!("{conflux_defender:#?}");
}
