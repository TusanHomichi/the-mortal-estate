//! The place the player is in: its ground as a slab on a plinth, the way a
//! diorama stands on a table, and what stands on it. Each side has its own
//! ground and its own scenery; only the player's side shows.

use crate::predict::Me;
use crate::seen::{Content, Seen, ground, model};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::world_serialization::WorldInstanceReady;
use tme_content::Sides;
use tme_sim::Side;
use tme_sim::catalogue::{Id, Place};

pub fn plugin(app: &mut App) {
    app.init_resource::<Drawn>()
        .add_systems(Update, (build, show_side).chain())
        .add_systems(Update, drift)
        .add_observer(glaze)
        .add_systems(
            PostUpdate,
            clear_view.after(bevy::transform::TransformSystems::Propagate),
        );
}

/// The place drawn now, and the side it's drawn for.
#[derive(Resource, Default)]
struct Drawn {
    place: Option<Id<Place>>,
    side: Option<Side>,
}

/// Everything drawn for a place, so it can all go when the player leaves.
#[derive(Component)]
struct Scenery;

/// Which sides something shows on.
#[derive(Component)]
pub struct OnSide(pub Sides);

impl OnSide {
    fn shows_on(&self, side: Side) -> bool {
        match self.0 {
            Sides::Both => true,
            Sides::Living => side == Side::Living,
            Sides::Lately => side == Side::Lately,
        }
    }
}

/// A light something gives off: windows and lanterns at dusk. The look
/// colours it for the side.
#[derive(Component)]
pub struct Glow;

/// How high above its foot a glowing thing's light hangs, in metres.
const GLOW_HEIGHT: f32 = 1.6;
/// How thick the ground is, and the plinth under it.
const GROUND: f32 = 0.4;
const PLINTH: f32 = 1.2;

#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    mut drawn: ResMut<Drawn>,
    seen: Res<Seen>,
    content: Res<Content>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    old: Query<Entity, With<Scenery>>,
) {
    let Some(you) = &seen.you else {
        return;
    };
    if drawn.place.as_ref() == Some(&you.body.place) {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    drawn.place = Some(you.body.place.clone());
    drawn.side = None;
    let Some(scenery) = content.0.scenery.get(&you.body.place) else {
        return;
    };
    let place = content.0.catalogue.place(&you.body.place);

    let (min, max) = (ground(scenery.bounds.min), ground(scenery.bounds.max));
    let middle = (min + max) / 2.0;
    let size = (max - min).abs();
    let slab = |height: f32, margin: f32| Cuboid::new(size.x + margin, height, size.z + margin);
    commands.spawn((
        Scenery,
        Mesh3d(meshes.add(slab(PLINTH, 1.6))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.11, 0.08),
            perceptual_roughness: 0.8,
            ..default()
        })),
        Transform::from_translation(middle.with_y(-GROUND - PLINTH / 2.0)),
    ));
    for (side, sides, colour) in [
        (Side::Living, Sides::Living, scenery.ground_living),
        (Side::Lately, Sides::Lately, scenery.ground_lately),
    ] {
        let (surface, plants) =
            crate::meadow::surface(scenery, place.solids(side), colour, side == Side::Lately);
        for mesh in [surface, plants] {
            if mesh.count_vertices() == 0 {
                continue;
            }
            commands.spawn((
                Scenery,
                OnSide(sides),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(materials.add(StandardMaterial {
                    perceptual_roughness: 1.0,
                    reflectance: 0.1,
                    cull_mode: None,
                    double_sided: true,
                    ..default()
                })),
            ));
        }
        let [r, g, b] = colour;
        commands.spawn((
            Scenery,
            OnSide(sides),
            Mesh3d(meshes.add(slab(GROUND, 0.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::from_translation(middle.with_y(-GROUND / 2.0 - 0.005)),
        ));
    }

    let mote = meshes.add(Sphere::new(0.026).mesh().ico(1).unwrap());
    let gleam = materials.add(StandardMaterial::default());
    let mut random = tme_sim::rng::Rng::new(27);
    for prop in &scenery.props {
        let at = ground(prop.at);
        let root = commands
            .spawn((
                Scenery,
                OnSide(prop.sides),
                WorldAssetRoot(
                    assets.load(GltfAssetLabel::Scene(0).from_asset(model(&prop.model))),
                ),
                Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(prop.turn.to_radians()))
                    .with_scale(Vec3::splat(prop.scale)),
            ))
            .id();
        if prop.glow {
            if prop.model.starts_with("kaykit-hexagon/") {
                commands.entity(root).insert(Glass::Window);
            } else if prop.model.starts_with("kaykit-halloween/") {
                commands.entity(root).insert(Glass::Lantern);
            }
            for _ in 0..10 {
                let angle = random.below(628) as f32 * 0.01;
                let radius = 1.7 + random.below(220) as f32 * 0.01;
                let home = at
                    + Vec3::new(
                        angle.sin() * radius,
                        0.45 + random.below(90) as f32 * 0.01,
                        angle.cos() * radius,
                    );
                commands.spawn((
                    Scenery,
                    OnSide(prop.sides),
                    Glow,
                    Firefly {
                        home,
                        phase: random.below(628) as f32 * 0.01,
                    },
                    Mesh3d(mote.clone()),
                    MeshMaterial3d(gleam.clone()),
                    bevy::light::NotShadowCaster,
                ));
            }
            commands.spawn((
                Scenery,
                OnSide(prop.sides),
                Glow,
                PointLight {
                    range: 10.0,
                    radius: 0.3,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(at.with_y(GLOW_HEIGHT)),
            ));
        }
    }

    // Where the two sides touch: a ring the dead can see, and step into.
    let ring = materials.add(StandardMaterial {
        base_color: Color::srgb(0.5, 0.95, 0.9),
        emissive: LinearRgba::rgb(0.6, 3.0, 2.6),
        ..default()
    });
    for threshold in &place.thresholds {
        let r = threshold.radius as f32 / 1000.0;
        let at = ground(threshold.at);
        commands.spawn((
            Scenery,
            OnSide(Sides::Lately),
            Mesh3d(meshes.add(Torus::new(r - 0.08, r))),
            MeshMaterial3d(ring.clone()),
            Transform::from_translation(at.with_y(0.03)),
        ));
        commands.spawn((
            Scenery,
            OnSide(Sides::Lately),
            PointLight {
                color: Color::srgb(0.5, 1.0, 0.92),
                intensity: 120_000.0,
                range: 8.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at.with_y(1.0)),
        ));
    }
}

/// Show what belongs to the player's side, and hide the rest.
fn show_side(
    mut drawn: ResMut<Drawn>,
    seen: Res<Seen>,
    mut things: Query<(&OnSide, &mut Visibility)>,
    added: Query<(), Added<OnSide>>,
) {
    let Some(you) = &seen.you else {
        return;
    };
    let side = you.body.side;
    if drawn.side == Some(side) && added.is_empty() {
        return;
    }
    drawn.side = Some(side);
    for (on, mut visibility) in &mut things {
        *visibility = if on.shows_on(side) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

/// Pinpoints in the grass around the lamps, drifting in and out of sight.
#[derive(Component)]
struct Firefly {
    home: Vec3,
    phase: f32,
}

fn drift(time: Res<Time>, mut motes: Query<(&Firefly, &mut Transform)>) {
    for (mote, mut transform) in &mut motes {
        let t = time.elapsed_secs() + mote.phase;
        transform.translation = mote.home
            + Vec3::new(
                0.34 * t.sin(),
                0.22 * (t * 1.6).cos(),
                0.28 * (t * 0.7).sin(),
            );
        transform.scale = Vec3::splat(0.55 + 0.5 * (t * 2.).sin());
    }
}

/// Where the glass lies on each kit's colour atlas. A matching emission
/// mask lights just those faces, leaving the timber and iron dark.
#[derive(Component)]
enum Glass {
    Window,
    Lantern,
}

impl Glass {
    fn mask(&self) -> Image {
        let (left, right, top, bottom) = match self {
            Self::Window => (0.78, 0.85, 0.28, 0.46),
            Self::Lantern => (0.26, 0.36, 0.75, 1.0),
        };
        let size = 128;
        let mut pixels = Vec::new();
        for y in 0..size {
            for x in 0..size {
                let (u, v) = (
                    (x as f32 + 0.5) / size as f32,
                    (y as f32 + 0.5) / size as f32,
                );
                let value = if (left..right).contains(&u) && (top..bottom).contains(&v) {
                    255
                } else {
                    0
                };
                pixels.extend([value, value, value, 255]);
            }
        }
        Image::new(
            Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8Unorm,
            default(),
        )
    }
}

/// Keep each glowing instance's material separate from unlit copies.
fn glaze(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    glass: Query<&Glass>,
    children: Query<&Children>,
    meshes: Query<&MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Ok(glass) = glass.get(ready.entity) else {
        return;
    };
    let mask = images.add(glass.mask());
    for e in children.iter_descendants(ready.entity) {
        let Ok(handle) = meshes.get(e) else { continue };
        let Some(mut material) = materials.get(handle).cloned() else {
            continue;
        };
        material.emissive_texture = Some(mask.clone());
        commands
            .entity(e)
            .insert((Glow, MeshMaterial3d(materials.add(material))));
    }
}

#[derive(Component)]
pub struct Obscured(pub Handle<StandardMaterial>);

/// Keep a view of the player through the canopy. Only test placed models,
/// never the ground cover or another body. Trace to the player's shoulders
/// so a low object at their feet stays solid.
#[allow(clippy::too_many_arguments)]
fn clear_view(
    me: Res<Me>,
    camera: Single<&GlobalTransform, With<Camera3d>>,
    mut rays: MeshRayCast,
    parents: Query<&ChildOf>,
    props: Query<(), (With<Scenery>, With<WorldAssetRoot>)>,
    mut meshes: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
    hidden: Query<(Entity, &Obscured)>,
) {
    if !me.known {
        return;
    }
    let eye = camera.translation();
    let target = me.shown + Vec3::Y * 0.85 - eye;
    let Ok(dir) = Dir3::new(target) else { return };
    let placed = |e| parents.iter_ancestors(e).any(|p| props.contains(p));
    let ray = Ray3d::new(eye, dir);
    let hits = rays.cast_ray(
        ray,
        &MeshRayCastSettings::default()
            .with_filter(&placed)
            .with_early_exit_test(&|_| false),
    );
    let blocking = &hits[..hits.partition_point(|(_, hit)| hit.distance < target.length())];
    for (e, original) in &hidden {
        if !blocking.iter().any(|(hit, _)| *hit == e) {
            commands
                .entity(e)
                .remove::<Obscured>()
                .insert(MeshMaterial3d(original.0.clone()));
        }
    }
    for &(e, _) in blocking {
        if hidden.contains(e) {
            continue;
        }
        let Ok(mut handle) = meshes.get_mut(e) else {
            continue;
        };
        let Some(mut faded) = materials.get(&*handle).cloned() else {
            continue;
        };
        faded.alpha_mode = AlphaMode::Blend;
        faded.base_color.set_alpha(0.17);
        commands.entity(e).insert(Obscured(handle.0.clone()));
        handle.0 = materials.add(faded);
    }
}
