use multi_index_map::MultiIndexMap;

#[derive(MultiIndexMap)]
pub struct User {
    #[multi_index(hashed_unique)]
    pub id: u64,
    #[multi_index(ordered_non_unique)]
    pub team: String,
    pub label: String,
}

pub fn example() -> MultiIndexUserMap {
    let mut map = MultiIndexUserMap::default();
    map.insert(User {
        id: 1,
        team: "tools".into(),
        label: "example".into(),
    });
    if let Some((label,)) = map.get_mut_by_id(&1u64) {
        label.push('!');
    }
    let _ = map.get_by_team("tools");
    map
}
