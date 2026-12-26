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
}

impl Encounter {
    fn new(name: String, roles: Vec<Role>) -> Self {
        Self { name, roles }
    }

    fn output(&self) {
        println!("Encounter: {}, with the following roles:", &self.name);
        for role in &self.roles {
            role.output()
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

    let oracle_clearer = Role::new(
        String::from("Oracle Clearer"),
        String::from("Clear the oracles."),
        2,
        Some(String::from("Inside")),
    );

    let conflux_defender = Role::new(
        String::from("Conflux Defender"),
        String::from("Defend confluxes & clear ads."),
        6,
        None,
    );
    conflux_defender.output();

    let atheon_roles: Vec<Role> = vec![shieldbearer, oracle_clearer];

    let encounter_atheon = Encounter::new(String::from("Atheon"), atheon_roles);

    encounter_atheon.output();
}
