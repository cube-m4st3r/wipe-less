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
        let player_wording = if self.player_count > 1 {
            "players"
        } else {
            "player"
        };

        match &self.team {
            None => println!("{} ({} {})", self.name, self.player_count, player_wording),
            Some(team_name) => println!(
                "{} ({} {}, team: {})",
                self.name, self.player_count, player_wording, team_name
            ),
        }
    }
}

struct Encounter {
    name: String,
    roles: Vec<Role>,
    boss: Option<String>,
}

impl Encounter {
    fn new(name: String, roles: Vec<Role>, boss: Option<String>) -> Self {
        Self { name, roles, boss }
    }

    fn output(&self) {
        println!("Encounter: {}, with the following roles:", self.name);
        for role in &self.roles {
            role.output();
        }
        if let Some(boss_name) = &self.boss {
            println!("With the following Boss: {}", boss_name)
        }
    }
}

fn main() {
    // atheon encounter section

    let shieldbearer = Role::new(
        String::from("Shieldbearer"),
        String::from("Picks up the shield and cleanses the debuff."),
        1,
        Some(String::from("Inside")),
    );

    let oracle_clearer = Role::new(
        String::from("Oracle Clearer"),
        String::from("Clear the oracles."),
        2,
        Some(String::from("Inside")),
    );

    let atheon_boss = "Atheon, Time's Conflux";

    let atheon_roles = vec![shieldbearer, oracle_clearer];

    let encounter_atheon = Encounter::new(
        String::from("Atheon, Time's Conflux"),
        atheon_roles,
        Some(String::from(atheon_boss)),
    );

    encounter_atheon.output();

    // confluxes encounter section

    let conflux_defender = Role::new(
        String::from("Conflux Defender"),
        String::from("Defend confluxes & clear ads."),
        6,
        None,
    );

    let conflux_roles = vec![conflux_defender];

    let encounter_confluxes = Encounter::new(String::from("Confluxes"), conflux_roles, None);

    encounter_confluxes.output();
}
