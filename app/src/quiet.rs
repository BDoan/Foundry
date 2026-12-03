//! An editor makes no noise. Kiln is a game engine: on its own it starts a looping music pad
//! and a wind bed, and its touch buttons click. Foundry switches all of that off at startup
//! (owner, 2026-12-03: "The music and sounds are unnecessary").
//!
//! Kiln builds its sound bank in `PreStartup`; this runs in `Startup`, before any of Kiln's
//! `Update` systems can start a track, so nothing ever plays: the music and ambience tracks are
//! cleared, the bank is emptied (so a button press finds no sound to play) and the master volume
//! is zero in case something new appears in a later Kiln.
//!
//! Bevy's audio output itself stays open (silent): closing it needs Kiln's plugin set to be
//! configurable, which the editor plugin set (spike S4) decides.

use bevy::prelude::*;
use kiln::prelude::*;
use kiln::sfx::SfxBank;

pub struct QuietPlugin;

impl Plugin for QuietPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, silence_kiln_audio);
    }
}

fn silence_kiln_audio(
    mut music: ResMut<Music>,
    mut ambience: ResMut<Ambience>,
    mut mix: ResMut<AudioMix>,
    bank: Option<ResMut<SfxBank>>,
) {
    music.calm = None;
    music.tension = None;
    music.combat = None;
    ambience.0 = None;
    mix.master = 0.0;
    if let Some(mut bank) = bank {
        bank.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use kiln::sfx::Sfx;
    use std::collections::HashMap;

    #[test]
    fn nothing_left_to_play() {
        let mut world = World::new();
        let mut music = Music::default();
        music.calm = Some(Handle::default());
        world.insert_resource(music);
        world.insert_resource(Ambience(Some(Handle::default())));
        world.insert_resource(AudioMix::default());
        world.insert_resource(SfxBank(HashMap::from([(Sfx::Click, vec![Handle::default()])])));

        world.run_system_once(silence_kiln_audio).unwrap();

        let music = world.resource::<Music>();
        assert!(music.calm.is_none() && music.tension.is_none() && music.combat.is_none());
        assert!(world.resource::<Ambience>().0.is_none());
        assert_eq!(world.resource::<AudioMix>().master, 0.0);
        assert!(world.resource::<SfxBank>().0.is_empty());
    }
}
