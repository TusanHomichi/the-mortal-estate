//! Lantern: the land at dusk, a low warm sun throwing long shadows, cool
//! shade, glowing windows, haze at the edges. Lately is the same scene lit
//! from below in teal, with rose light on the stone and indigo shade.

use crate::predict::Me;
use crate::scene::{Glow, Obscured};
use crate::seen::Seen;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use tme_sim::Side;

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(LANTERN.haze))
        .add_systems(Startup, setup)
        .add_systems(Update, follow_side)
        .add_systems(
            PostUpdate,
            fill.before(bevy::transform::TransformSystems::Propagate),
        );
}

/// The sun, low in the north-west.
#[derive(Component)]
struct Sun;

/// Light from below, which only Lately has.
#[derive(Component)]
struct Under;

/// One side's lighting.
struct Lighting {
    sun: Color,
    sun_lux: f32,
    under: Color,
    under_lux: f32,
    shade: Color,
    shade_brightness: f32,
    glow: Color,
    glow_lumens: f32,
    haze: Color,
    saturation: f32,
    exposure: f32,
}

const LANTERN: Lighting = Lighting {
    sun: Color::srgb(1.0, 0.74, 0.46),
    sun_lux: 4_600.0,
    under: Color::BLACK,
    under_lux: 0.0,
    shade: Color::srgb(0.46, 0.53, 0.95),
    shade_brightness: 950.0,
    glow: Color::srgb(1.0, 0.58, 0.21),
    glow_lumens: 670_000.0,
    haze: Color::srgb(0.34, 0.25, 0.37),
    saturation: 1.06,
    exposure: -0.28,
};

const LATELY: Lighting = Lighting {
    sun: Color::srgb(1.0, 0.61, 0.85),
    sun_lux: 3_900.0,
    under: Color::srgb(0.16, 1.0, 0.81),
    under_lux: 4_600.0,
    shade: Color::srgb(0.46, 0.36, 0.93),
    shade_brightness: 960.0,
    glow: Color::srgb(0.18, 1.0, 0.9),
    glow_lumens: 340_000.0,
    haze: Color::srgb(0.32, 0.19, 0.47),
    saturation: 1.13,
    exposure: -0.15,
};

/// Haze starts a little past the player and hides the far edge of the
/// view, metres from the camera.
const HAZE_FROM: f32 = 33.0;
const HAZE_TO: f32 = 57.0;

/// A soft light just over the player's shoulder keeps the hood and
/// hands legible in shade, even as the sun falls behind a roof.
#[derive(Component)]
struct Fill;

fn fill(
    me: Res<Me>,
    seen: Res<Seen>,
    light: Single<(&mut Transform, &mut PointLight), With<Fill>>,
) {
    let Some(you) = &seen.you else { return };
    let (mut transform, mut light) = light.into_inner();
    transform.translation = me.shown + Vec3::new(-0.75, 2.15, 0.6);
    light.color = match you.body.side {
        Side::Living => Color::srgb(1.0, 0.84, 0.57),
        Side::Lately => LATELY.glow,
    };
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Fill,
        PointLight {
            intensity: 155_000.,
            range: 3.8,
            radius: 0.55,
            shadow_maps_enabled: false,
            ..default()
        },
    ));
    commands.spawn((
        Sun,
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            minimum_distance: 1.0,
            first_cascade_far_bound: 45.0,
            maximum_distance: 90.0,
            ..default()
        }
        .build(),
        // From the north-west, under thirty degrees up the sky.
        Transform::from_xyz(-9.0, 6.0, -6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Under,
        DirectionalLight {
            shadow_maps_enabled: false,
            ..default()
        },
        // From below and to the south, so it catches what faces the camera.
        Transform::from_xyz(2.0, -3.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Light the scene for the side the player is on, when that changes.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn follow_side(
    seen: Res<Seen>,
    mut lit: Local<Option<Side>>,
    mut clear: ResMut<ClearColor>,
    camera: Single<(&mut DistanceFog, &mut ColorGrading, &mut AmbientLight)>,
    mut lights: ParamSet<(
        Single<&mut DirectionalLight, With<Sun>>,
        Single<&mut DirectionalLight, With<Under>>,
        Query<&mut PointLight, With<Glow>>,
    )>,
    added: Query<(), Added<Glow>>,
    glass: Query<(&MeshMaterial3d<StandardMaterial>, Option<&Obscured>), With<Glow>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(you) = &seen.you else {
        return;
    };
    let side = you.body.side;
    if *lit == Some(side) && added.is_empty() {
        return;
    }
    *lit = Some(side);
    let l = match side {
        Side::Living => &LANTERN,
        Side::Lately => &LATELY,
    };
    clear.0 = l.haze;
    let (mut fog, mut grading, mut ambient) = camera.into_inner();
    *fog = DistanceFog {
        color: l.haze,
        directional_light_color: l.sun.with_alpha(0.25),
        directional_light_exponent: 12.0,
        falloff: FogFalloff::Linear {
            start: HAZE_FROM,
            end: HAZE_TO,
        },
    };
    grading.global.post_saturation = l.saturation;
    grading.global.exposure = l.exposure;
    ambient.color = l.shade;
    ambient.brightness = l.shade_brightness;
    {
        let mut sun = lights.p0();
        sun.color = l.sun;
        sun.illuminance = l.sun_lux;
    }
    {
        let mut under = lights.p1();
        under.color = l.under;
        under.illuminance = l.under_lux;
    }
    for (current, obscured) in &glass {
        // A window can be behind a cutaway when the player crosses sides.
        for handle in std::iter::once(&current.0).chain(obscured.map(|o| &o.0)) {
            if let Some(mut material) = materials.get_mut(handle) {
                material.emissive = l.glow.to_linear() * 16.0;
            }
        }
    }
    for mut glow in &mut lights.p2() {
        glow.color = l.glow;
        glow.intensity = l.glow_lumens;
    }
}
