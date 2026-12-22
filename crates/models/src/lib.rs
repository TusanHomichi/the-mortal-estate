//! Models the kits don't have, built from simple solids and written as
//! glTF: low and faceted, to sit beside the kits' own. Each is a function of
//! nothing, so its file only changes when its code does, and a test holds
//! the committed file to what the code makes.

mod gltf;

pub use gltf::Part;

/// Every generated model, by its file name under `assets/models/generated/`.
pub fn all() -> Vec<(&'static str, String)> {
    vec![
        ("dun.gltf", dun()),
        ("rowan.gltf", rowan(false)),
        ("rowan_bloom.gltf", rowan(true)),
        ("runner.gltf", runner()),
    ]
}

/// The dun: low and broad, its head carried forward and down, a ridge of
/// rust-coloured bristles along its back, and two pale eyes. About 1.6 m long,
/// 0.8 m wide and 1.1 m high to the tips of its bristles; its nose points +Z,
/// as glTF faces.
pub fn dun() -> String {
    let mut hide = Part::new("hide", [0.23, 0.2, 0.18], 0.9, [0.0; 3]);
    let mut bristles = Part::new("bristles", [0.42, 0.2, 0.11], 0.8, [0.0; 3]);
    let mut eyes = Part::new("eyes", [0.95, 0.9, 0.7], 0.4, [1.0, 0.85, 0.5]);

    // The body, an egg lower at the back; the head, forward and low.
    hide.ellipsoid([0.0, 0.45, -0.05], [0.42, 0.3, 0.6], 9, 5);
    hide.ellipsoid([0.0, 0.4, 0.58], [0.24, 0.2, 0.28], 7, 4);
    // A snout.
    hide.ellipsoid([0.0, 0.33, 0.8], [0.13, 0.1, 0.14], 6, 3);
    // Four short legs, splayed.
    for (x, z) in [(-0.3, 0.32), (0.3, 0.32), (-0.3, -0.42), (0.3, -0.42)] {
        hide.post([x, 0.0, z], [x * 0.85, 0.36, z * 0.9], 0.08, 5);
    }
    // The ridge: bristles from the crown to the haunches, leaning back,
    // longest over the shoulders.
    for i in 0..11 {
        let t = i as f32 / 10.0;
        let z = 0.62 - t * 1.15;
        let along = (z + 0.05) / 0.6;
        let top = 0.45 + 0.3 * (1.0 - along * along).max(0.0).sqrt();
        let length = 0.18 + 0.2 * (1.0 - (t - 0.3).abs() * 1.6).max(0.0);
        for x in [-0.07, 0.07] {
            let x = if i % 2 == 0 { x } else { x * 1.6 };
            bristles.spike(
                [x, top - 0.04, z],
                [x * 1.8, top + length, z - length * 0.7],
                0.05,
                4,
            );
        }
    }
    for x in [-0.11, 0.11] {
        eyes.ellipsoid([x, 0.47, 0.78], [0.035, 0.035, 0.03], 5, 3);
    }
    gltf::write(&[hide, bristles, eyes])
}

/// A forked rowan, in blossom in Lately and turning to copper and
/// gold in the living land. Offset crowns leave gaps for the sun.
fn rowan(bloom: bool) -> String {
    let mut bark = Part::new("bark", [0.12, 0.055, 0.044], 0.94, [0.; 3]);
    let mut crowns = if bloom {
        [
            Part::new("mulberry", [0.34, 0.048, 0.24], 0.9, [0.018, 0., 0.015]),
            Part::new("rose", [0.96, 0.19, 0.42], 0.9, [0.12, 0.008, 0.035]),
            Part::new("blush", [1., 0.62, 0.68], 0.9, [0.18, 0.035, 0.06]),
        ]
    } else {
        [
            Part::new("copper", [0.57, 0.1, 0.036], 0.92, [0.; 3]),
            Part::new("amber", [0.86, 0.245, 0.037], 0.92, [0.; 3]),
            Part::new("gold", [1., 0.49, 0.067], 0.92, [0.; 3]),
        ]
    };
    bark.post([0.; 3], [-0.09, 1.35, 0.], 0.16, 7);
    bark.spike([-0.09, 1.25, 0.], [0.2, 3.8, 0.1], 0.16, 7);
    for (x, y, z, r) in [
        (-1.05, 2.1, 0.3, 0.81),
        (0.25, 2.24, 0.96, 0.7),
        (0.84, 2.52, -0.45, 0.88),
        (-0.74, 2.8, -0.65, 0.9),
        (-0.25, 3.05, 0.43, 0.8),
        (0.18, 3.58, -0.14, 0.85),
    ] {
        bark.post([-0.06, y - 1.08, 0.], [x, y, z], 0.081, 5);
        let leaves = if y < 2.4 {
            &mut crowns[0]
        } else if y < 3.3 {
            &mut crowns[1]
        } else {
            &mut crowns[2]
        };
        leaves.ellipsoid([x, y, z], [r, r * 0.88, r * 0.95], 7, 4);
        leaves.ellipsoid(
            [x * 1.48, y - 0.18, z * 1.48],
            [r * 0.68, r * 0.56, r * 0.7],
            6,
            3,
        );
    }
    let [low, mid, high] = crowns;
    gltf::write(&[bark, low, mid, high])
}

/// A woven runner for the unburned hall. The same small diamond on
/// the stripe repeats down the centre in a larger weave.
fn runner() -> String {
    let mut wool = Part::new("madder", [0.54, 0.026, 0.095], 1., [0.06, 0.002, 0.009]);
    let mut trim = Part::new("ochre", [1., 0.6, 0.13], 1., [0.34, 0.13, 0.02]);
    let mut ink = Part::new("plum", [0.15, 0.02, 0.11], 1., [0.015, 0., 0.01]);
    wool.patch([0., 0.026, 0.], [1.7, 3.8], false);
    for sign in [-1., 1.] {
        ink.patch([sign * 1.39, 0.028, 0.], [0.18, 3.8], false);
        for x in [1.19, 1.59] {
            trim.patch([sign * x, 0.03, 0.], [0.026, 3.8], false);
        }
        trim.patch([0., 0.03, sign * 3.65], [1.17, 0.035], false);
        for i in -8..=8 {
            trim.patch([sign * 1.39, 0.032, i as f32 * 0.43], [0.095, 0.14], true);
        }
    }
    for i in -2..=2 {
        let z = i as f32 * 1.4;
        trim.patch([0., 0.028, z], [0.82, 0.66], true);
        ink.patch([0., 0.031, z], [0.73, 0.59], true);
        wool.patch([0., 0.034, z], [0.58, 0.47], true);
        trim.patch([0., 0.037, z], [0.14, 0.31], true);
    }
    gltf::write(&[wool, trim, ink])
}
