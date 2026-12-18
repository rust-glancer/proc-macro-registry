use immediate_stats::{Stat, StatContainer};

#[derive(StatContainer)]
pub struct Unit {
    pub health: Stat,
    #[stat_ignore]
    pub shield: Stat,
}
