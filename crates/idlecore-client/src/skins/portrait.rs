use bevy::prelude::*;

use super::{PlayerSkins, DIRECTIONS};

const FACING_YOU: usize = 3;
const FRAME_SECS: f32 = 0.22;

#[derive(Component)]
pub struct HeroFace(pub Option<String>);

pub fn frame_at(frames: usize, secs: f32) -> Option<usize> {
    let each = frames / DIRECTIONS;
    (each > 0).then(|| FACING_YOU * each + (secs / FRAME_SECS) as usize % each)
}

pub fn spawn(parent: &mut ChildSpawnerCommands, hero: Option<String>, size: f32) {
    parent.spawn((
        HeroFace(hero),
        Node { position_type: PositionType::Absolute, width: Val::Px(size), height: Val::Px(size), flex_shrink: 0.0, ..default() },
        ImageNode::default(),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

pub fn animate(time: Res<Time>, skins: Res<PlayerSkins>, mut faces: Query<(&HeroFace, &mut ImageNode, &mut Visibility, &InheritedVisibility)>) {
    for (face, mut image, mut vis, seen) in &mut faces {
        if !seen.get() && *vis != Visibility::Hidden {
            continue;
        }
        let Some(hero) = face.0.as_ref().or(skins.selected.as_ref()) else { continue };
        let Some(sheet) = skins.characters.get(hero) else { continue };
        let Some(h) = frame_at(sheet.idle.len(), time.elapsed_secs()).and_then(|i| sheet.idle.get(i)) else { continue };
        if image.image != *h {
            image.image = h.clone();
        }
        vis.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_portrait_faces_the_player_and_loops() {
        assert_eq!(frame_at(32, 0.0), Some(12));
        assert_eq!(frame_at(32, FRAME_SECS * 3.5), Some(15));
        assert_eq!(frame_at(32, FRAME_SECS * 4.5), Some(12));
        assert_eq!(frame_at(0, 1.0), None);
    }
}
