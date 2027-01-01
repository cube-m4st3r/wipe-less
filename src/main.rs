mod activity;
mod effect;
mod encounter;
mod mechanic;
mod role;

use crate::activity::{Activity, ActivityKind};
use crate::effect::{Effect, EffectKind};
use crate::encounter::Encounter;
use crate::mechanic::Mechanic;
use crate::role::Role;

fn main() {
    // atheon encounter section

    let marked_for_negation_debuff = Effect::new(
        String::from("Marked for Negation"),
        String::from("A debuff that will kill you, if you don't cleanse it."),
        EffectKind::Debuff,
    );
    let atheon_detain_debuff = Effect::new(
        String::from("Detain"),
        String::from(
            "A debuff that will spawn a cage around you, which will chain with other nearby players.",
        ),
        EffectKind::Debuff,
    );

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

    let atheon_dps_detain = Mechanic::new(
        String::from("Detain"),
        String::from(
            "During DPS Phase, a random player will be selected to be detained in time. Make sure to move away from nearby players to not include them inside of the detain cage.",
        ),
        vec![],
    );

    let atheon_shieldbearer = Mechanic::new(
        String::from("Shieldbearer"),
        String::from(
            "Pick up the Shield inside of the room, go all the way to the back from your starting point, with your team, and frequently BLOCK with your shield, to cleanse the debuff.",
        ),
        vec![String::from("Shieldbearer")],
    );

    let atheon_mechanics: Vec<Mechanic> = vec![atheon_dps_detain, atheon_shieldbearer]; // to-do: add oracle team (clear & read) and ad-clear team mechanic descriptions

    let encounter_atheon = Encounter::new(
        String::from("Atheon, Time's Conflux"),
        atheon_roles,
        Some(String::from(atheon_boss)),
        atheon_mechanics,
        vec![atheon_detain_debuff],
    );

    // confluxes encounter section

    let conflux_defender = Role::new(
        String::from("Conflux Defender"),
        String::from("Defend confluxes & clear ads."),
        6,
        None,
    );

    let conflux_roles = vec![conflux_defender];

    let confluxes_mechanics_role_names = vec![String::from("Conflux Defender")];

    let mut confluxes_mechanics: Vec<Mechanic> = Vec::with_capacity(2);
    let confluxes_ad_clear = Mechanic::new(
        String::from("Ad-Clear"),
        String::from(
            "Clear the enemies spawning inside of the room. Make sure to also kill the Hobgoblins spawning further in the back, on either the platforms or walls.",
        ),
        confluxes_mechanics_role_names,
    );

    confluxes_mechanics.push(confluxes_ad_clear);

    let encounter_confluxes = Encounter::new(
        String::from("Confluxes"),
        conflux_roles,
        None,
        confluxes_mechanics,
        vec![marked_for_negation_debuff],
    );

    // Vault of Glass raid section

    let vault_of_glass_encounters = vec![encounter_confluxes, encounter_atheon];
    let vault_of_glass_raid = Activity::new(
        String::from("Vault of Glass"),
        vault_of_glass_encounters,
        ActivityKind::Raid,
    );

    vault_of_glass_raid.output();
}
