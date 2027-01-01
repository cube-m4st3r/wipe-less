#[derive(Debug)]
pub enum EffectKind {
    Buff,
    Debuff,
}

pub struct Effect {
    name: String,
    description: String,
    kind: EffectKind,
}

impl Effect {
    pub fn new(name: String, description: String, kind: EffectKind) -> Self {
        Self {
            name,
            description,
            kind,
        }
    }

    pub fn output(&self) {
        println!("{:?}: {}, {}", self.kind, self.name, self.description);
    }
}
