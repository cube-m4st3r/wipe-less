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

    fn output(&self) {
        match &self.team {
            None => println!("{} ({} players)", self.name, self.player_count),
            Some(team_name) => println!(
                "{} ({} player, team: {})",
                self.name, self.player_count, team_name
            ),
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
    shieldbearer.output();

    let oracle_clearer = Role::new(
        String::from("Oracle Clearer"),
        String::from("Clear the oracles."),
        2,
        Some(String::from("Inside")),
    );
    oracle_clearer.output();

    let conflux_defender = Role::new(
        String::from("Conflux Defender"),
        String::from("Defend confluxes & clear ads."),
        6,
        None,
    );
    conflux_defender.output();
}
