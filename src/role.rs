#[derive(Debug)]
pub struct Role {
    name: String,
    task_description: String,
    player_count: u8,
    team: Option<String>,
}

impl Role {
    pub fn new(
        name: String,
        task_description: String,
        player_count: u8,
        team: Option<String>,
    ) -> Self {
        Self {
            name,
            task_description,
            player_count,
            team,
        }
    }

    pub fn output(&self) {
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
