//! The black hole behind the launcher.
//!
//! [`Scene`] decides what is happening, [`Renderer`] draws it. Neither knows about the window or the interface.

mod events;
mod intro;
mod math;
mod mesh;
mod renderer;
mod scene;
mod star;

pub use events::Event;
pub use renderer::{Frame, Renderer};
pub use scene::{Layout, Options, Palette, Quality, Scene};

#[cfg(test)]
mod tests {
    use super::*;

    const LAYOUT: Layout = Layout {
        size: [1280.0, 800.0],
        hole: [640.0, 400.0],
        hole_radius: 110.0,
        pixels_per_point: 1.0,
        words: false,
        grid: false,
        pointer: [0.0; 2],
    };

    fn is_sane(frame: &Frame) -> bool {
        bytemuck::cast_slice::<_, f32>(std::slice::from_ref(&frame.uniforms))
            .iter()
            .all(|v| v.is_finite())
            && frame
                .points
                .iter()
                .all(|p| p.pos.iter().chain(&p.tint).all(|v| v.is_finite()))
    }

    #[test]
    fn the_intro_plays_through_and_hands_over_to_the_menu() {
        for (short, expected) in [(false, 15.8_f32), (true, 3.8)] {
            let mut scene = Scene::new(1);
            scene.play_intro(short);
            let (mut time, mut saw_title) = (0.0, false);
            while scene.intro_time().is_some() {
                scene.update(1.0 / 60.0, &LAYOUT);
                assert!(is_sane(&scene.frame(&LAYOUT)));
                saw_title |= scene.show_title();
                time += 1.0 / 60.0;
                assert!(time < 20.0, "the intro never ended");
            }
            assert!((time - expected).abs() < 0.1, "took {time}s");
            assert!(saw_title && scene.show_menu());
            assert_eq!((scene.fall, scene.flash), (0.0, 0.0));
        }
    }

    #[test]
    fn events_keep_coming_and_nothing_piles_up() {
        let mut scene = Scene::new(9);
        let (mut most, mut captions) = (0, std::collections::HashSet::new());
        for _ in 0..(60 * 60 * 5) {
            scene.update(1.0 / 60.0, &LAYOUT);
            captions.extend(scene.caption());
        }
        for _ in 0..600 {
            scene.update(1.0 / 60.0, &LAYOUT);
            let frame = scene.frame(&LAYOUT);
            assert!(is_sane(&frame));
            most = most.max(frame.points.len());
        }
        assert_eq!(captions.len(), Event::ALL.len(), "only saw {captions:?}");
        assert!(
            most <= 7000,
            "{most} points is more than the renderer can hold"
        );
    }
}
