#![cfg(test)]

use bevy_asset::{Asset, Handle, VisitAssetDependencies};
use bevy_reflect::TypePath;

#[derive(Asset, TypePath)]
struct Document {
    #[dependency]
    texture: Handle<Document>,
    fallback: Handle<Document>,
}

#[derive(VisitAssetDependencies)]
enum Part<T>
where
    T: VisitAssetDependencies,
{
    Texture(#[dependency] T),
    Empty,
}

#[test]
fn dependency_visits_follow_the_marked_fields() {
    fn asset<T: Asset>() {}
    asset::<Document>();

    let document = Document {
        texture: Handle::default(),
        fallback: Handle::default(),
    };
    let mut visited = Vec::new();
    document.visit_dependencies(&mut |id| visited.push(id));
    assert_eq!(visited.len(), 1);

    let part = Part::Texture(document.fallback);
    part.visit_dependencies(&mut |id| visited.push(id));
    assert_eq!(visited.len(), 2);
}
