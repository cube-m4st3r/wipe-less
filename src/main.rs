mod role;

use crate::role::Role;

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

enum ActivityKind {
    Raid,
    Dungeon,
}

struct Activity {
    name: String,
    encounters: Vec<Encounter>,
    kind: ActivityKind,
}

impl Activity {
    fn new(name: String, encounters: Vec<Encounter>, kind: ActivityKind) -> Self {
        Self {
            name,
            encounters,
            kind,
        }
    }

    fn output(&self) {
        let activity_kind: &str = match self.kind {
            ActivityKind::Dungeon => "Dungeon",
            ActivityKind::Raid => "Raid",
        };

        let encounter_wording: &str = if self.encounters.len() > 1 {
            "Encounters"
        } else {
            "Encounter"
        };
        println!(
            "{}: {}, with the following {}:",
            activity_kind, self.name, encounter_wording
        );
        for encounter in &self.encounters {
            encounter.output();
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

    // confluxes encounter section

    let conflux_defender = Role::new(
        String::from("Conflux Defender"),
        String::from("Defend confluxes & clear ads."),
        6,
        None,
    );

    let conflux_roles = vec![conflux_defender];

    let encounter_confluxes = Encounter::new(String::from("Confluxes"), conflux_roles, None);

    // Vault of Glass raid section

    let vault_of_glass_encounters = vec![encounter_confluxes, encounter_atheon];
    let vault_of_glass_raid = Activity::new(
        String::from("Vault of Glass"),
        vault_of_glass_encounters,
        ActivityKind::Raid,
    );

    vault_of_glass_raid.output();
}
