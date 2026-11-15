//! A fixed synthetic CPU correctness experiment. No timing or GPU claims.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

type Pixel = [u8; 4];
const BACKGROUND: Pixel = [17, 23, 31, 255];
const WIDTH: usize = 48;
const HEIGHT: usize = 32;
const FIXTURE_ID: &str = "clipped-overlap-move-recolor-v1";

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    rgba: Pixel,
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
}

impl Bounds {
    fn intersect(self, other: Self) -> Option<Self> {
        let result = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (result.left < result.right && result.top < result.bottom).then_some(result)
    }

    fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

impl Rect {
    fn bounds(self) -> Bounds {
        Bounds {
            left: i64::from(self.x),
            top: i64::from(self.y),
            right: i64::from(self.x) + i64::from(self.width),
            bottom: i64::from(self.y) + i64::from(self.height),
        }
    }
}

/// Straight-alpha source-over in byte channel space (not linear-light blending).
/// D = sa*255 + da*(255-sa); alpha = round(D/255).
/// Each color = round((sc*sa*255 + dc*da*(255-sa))/D), ties upwards.
/// A zero-alpha result is canonical transparent black. All arithmetic fits u32.
fn source_over(destination: Pixel, source: Pixel) -> Pixel {
    let sa = u32::from(source[3]);
    let da = u32::from(destination[3]);
    let inverse = 255 - sa;
    let denominator = sa * 255 + da * inverse;
    if denominator == 0 {
        return [0; 4];
    }
    let mut result = [0; 4];
    for channel in 0..3 {
        let numerator =
            u32::from(source[channel]) * sa * 255 + u32::from(destination[channel]) * da * inverse;
        result[channel] = ((numerator + denominator / 2) / denominator) as u8;
    }
    result[3] = ((denominator + 127) / 255) as u8;
    result
}

#[derive(Clone)]
struct Image {
    width: usize,
    height: usize,
    pixels: Vec<Pixel>,
}

impl Image {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![BACKGROUND; width * height],
        }
    }

    fn bounds(&self) -> Bounds {
        Bounds {
            left: 0,
            top: 0,
            right: self.width as i64,
            bottom: self.height as i64,
        }
    }

    fn repaint(&mut self, scene: &[Rect], damage: Bounds) -> usize {
        let Some(damage) = damage.intersect(self.bounds()) else {
            return 0;
        };
        for y in damage.top..damage.bottom {
            for x in damage.left..damage.right {
                self.pixels[y as usize * self.width + x as usize] = BACKGROUND;
            }
        }
        // Recompose every intersecting layer in order, including unchanged rectangles.
        for rect in scene {
            let Some(area) = rect.bounds().intersect(damage) else {
                continue;
            };
            for y in area.top..area.bottom {
                for x in area.left..area.right {
                    let pixel = &mut self.pixels[y as usize * self.width + x as usize];
                    *pixel = source_over(*pixel, rect.rgba);
                }
            }
        }
        ((damage.right - damage.left) * (damage.bottom - damage.top)) as usize
    }

    fn full(scene: &[Rect]) -> Self {
        let mut image = Self::new(WIDTH, HEIGHT);
        image.repaint(scene, image.bounds());
        image
    }

    fn ppm(&self) -> Vec<u8> {
        let mut bytes = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        // The fixed fixture's opaque background makes every output alpha 255.
        for pixel in &self.pixels {
            bytes.extend_from_slice(&pixel[..3]);
        }
        bytes
    }
}

#[derive(Debug)]
struct Comparison {
    mismatched_pixels: usize,
    first: Option<(usize, Pixel, Pixel)>,
}

fn compare(expected: &Image, actual: &Image) -> Comparison {
    assert_eq!(
        (expected.width, expected.height),
        (actual.width, actual.height)
    );
    let mut result = Comparison {
        mismatched_pixels: 0,
        first: None,
    };
    for (index, (&expected, &actual)) in expected.pixels.iter().zip(&actual.pixels).enumerate() {
        if expected != actual {
            result.mismatched_pixels += 1;
            result.first.get_or_insert((index, expected, actual));
        }
    }
    result
}

fn fixtures() -> (Vec<Rect>, Vec<Rect>) {
    let before = vec![
        Rect {
            x: -4,
            y: 3,
            width: 24,
            height: 16,
            rgba: [220, 40, 32, 192],
        },
        Rect {
            x: 5,
            y: 7,
            width: 15,
            height: 13,
            rgba: [40, 190, 240, 128],
        },
        Rect {
            x: 13,
            y: 5,
            width: 13,
            height: 21,
            rgba: [250, 220, 65, 96],
        },
    ];
    let mut after = before.clone();
    after[1] = Rect {
        x: 19,
        y: 11,
        width: 17,
        height: 15,
        rgba: [70, 230, 90, 160],
    };
    (before, after)
}

fn scene_json(scene: &[Rect]) -> String {
    let items: Vec<_> = scene
        .iter()
        .map(|r| {
            format!(
                "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{},\"rgba\":{:?}}}",
                r.x, r.y, r.width, r.height, r.rgba
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn comparison_json(result: &Comparison) -> String {
    let first = result.first.map_or_else(
        || "null".to_owned(),
        |(index, expected, actual)| {
            format!(
                "{{\"x\":{},\"y\":{},\"expected\":{:?},\"actual\":{:?}}}",
                index % WIDTH,
                index / WIDTH,
                expected,
                actual
            )
        },
    );
    format!(
        "{{\"equal\":{},\"mismatched_pixels\":{},\"first_mismatch\":{first}}}",
        result.mismatched_pixels == 0,
        result.mismatched_pixels
    )
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("create {}: {error}", path.display()))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("write {}: {error}", path.display()))
}

/// Observations from a successful fixed correctness run, never a performance result.
#[derive(Debug)]
pub struct RunSummary {
    pub compared_pixels: usize,
    pub damage_pixels: usize,
    pub negative_control_mismatches: usize,
}

/// Writes captures and a report into a newly created directory, then COMPLETE last.
/// A failed write or failed correctness/control check leaves no COMPLETE marker.
/// The revision is caller-supplied provenance; this function does not verify a Git checkout.
pub fn run_reference(output: &Path, source_revision: &str) -> Result<RunSummary, String> {
    if source_revision.len() != 40 || !source_revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("source revision must be exactly 40 hexadecimal characters".into());
    }
    fs::create_dir(output).map_err(|error| {
        format!(
        "create fresh output directory {}: {error}; it must not exist and its parent must exist",
        output.display()
    )
    })?;
    let (before_scene, after_scene) = fixtures();
    let before = Image::full(&before_scene);
    let expected = Image::full(&after_scene);
    let damage = before_scene[1].bounds().union(after_scene[1].bounds());
    let mut incremental = before.clone();
    let damage_pixels = incremental.repaint(&after_scene, damage);
    let positive = compare(&expected, &incremental);
    // Deliberately omit old bounds: the oracle must catch retained pixels after the move.
    let mut incomplete = before.clone();
    incomplete.repaint(&after_scene, after_scene[1].bounds());
    let negative = compare(&expected, &incomplete);
    let mut mismatch_mask = Image::new(WIDTH, HEIGHT);
    for ((pixel, wanted), actual) in mismatch_mask
        .pixels
        .iter_mut()
        .zip(&expected.pixels)
        .zip(&incomplete.pixels)
    {
        *pixel = if wanted == actual {
            [0, 0, 0, 255]
        } else {
            [255, 0, 255, 255]
        };
    }
    for (name, image) in [
        ("before.ppm", &before),
        ("after-full.ppm", &expected),
        ("after-damage.ppm", &incremental),
        ("negative-incomplete.ppm", &incomplete),
        ("negative-mismatch-mask.ppm", &mismatch_mask),
    ] {
        write_new(&output.join(name), &image.ppm())?;
    }
    let passed = positive.mismatched_pixels == 0 && negative.mismatched_pixels > 0;
    let report = format!(concat!(
        "{{\n  \"schema_version\": 1,\n  \"protocol_id\": \"cpu-damage-v1\",\n  \"status\": \"{}\",\n",
        "  \"workload\": \"synthetic_cpu_correctness\",\n",
        "  \"renderer\": {{\"name\":\"integer_rgba_reference\",\"status\":\"cpu_only\",",
        "\"gpu_executed\":false,\"performance_measured\":false}},\n",
        "  \"source_revision\": \"{}\",\n  \"revision_provenance\": \"caller_supplied_unverified\",\n",
        "  \"fixture_id\": \"{}\",\n  \"config\": {{\"width\":{},\"height\":{},",
        "\"background_rgba\":{:?},\"bounds\":\"half_open\",",
        "\"color_space\":\"byte_channels_no_linearization\",",
        "\"alpha\":\"straight_source_over_integer_nearest_ties_up\"}},\n",
        "  \"before_rectangles_draw_order\": {},\n  \"after_rectangles_draw_order\": {},\n",
        "  \"changed_rectangle_index\": 1,\n  \"damage_bounds\": [{},{},{},{}],\n",
        "  \"compared_pixels\": {},\n  \"damage_pixels\": {},\n",
        "  \"full_vs_damage\": {},\n",
        "  \"negative_control\": {{\"fault\":\"omit_old_bounds\",",
        "\"expected\":\"mismatch\",\"comparison\":{}}},\n",
        "  \"captures\": [\"before.ppm\",\"after-full.ppm\",\"after-damage.ppm\",",
        "\"negative-incomplete.ppm\",\"negative-mismatch-mask.ppm\"]\n}}\n"
    ), if passed { "passed" } else { "failed" }, source_revision, FIXTURE_ID, WIDTH, HEIGHT,
        BACKGROUND, scene_json(&before_scene), scene_json(&after_scene),
        damage.left, damage.top, damage.right, damage.bottom, WIDTH * HEIGHT, damage_pixels,
        comparison_json(&positive), comparison_json(&negative));
    write_new(&output.join("report.json"), report.as_bytes())?;
    if !passed {
        return Err(
            "correctness or negative-control check failed; see report.json; no COMPLETE written"
                .into(),
        );
    }
    let pending = output.join("COMPLETE.pending");
    write_new(
        &pending,
        b"synthetic CPU correctness checks passed; no GPU or performance claim\n",
    )?;
    fs::rename(&pending, output.join("COMPLETE"))
        .map_err(|error| format!("publish COMPLETE: {error}"))?;
    Ok(RunSummary {
        compared_pixels: WIDTH * HEIGHT,
        damage_pixels,
        negative_control_mismatches: negative.mismatched_pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_has_known_expected_pixels() {
        assert_eq!(
            source_over([0, 0, 255, 255], [255, 0, 0, 128]),
            [128, 0, 127, 255]
        );
        assert_eq!(
            source_over([0; 4], [200, 100, 50, 128]),
            [200, 100, 50, 128]
        );
        assert_eq!(
            source_over([0, 255, 0, 128], [255, 0, 0, 128]),
            [170, 85, 0, 192]
        );
        assert_eq!(
            source_over([20, 40, 60, 255], [255, 255, 255, 0]),
            [20, 40, 60, 255]
        );
        assert_eq!(source_over([20, 40, 60, 0], [1, 2, 3, 0]), [0; 4]);
    }

    #[test]
    fn clipping_is_half_open_and_handles_large_coordinates() {
        let mut image = Image::new(3, 3);
        let rect = Rect {
            x: -1,
            y: -1,
            width: 2,
            height: 2,
            rgba: [255, 0, 0, 255],
        };
        image.repaint(&[rect], image.bounds());
        assert_eq!(image.pixels[0], [255, 0, 0, 255]);
        assert!(image.pixels[1..].iter().all(|p| *p == BACKGROUND));
        image.repaint(
            &[Rect {
                x: 2,
                y: 2,
                width: 5,
                height: 5,
                ..rect
            }],
            image.bounds(),
        );
        assert_eq!(image.pixels[8], [255, 0, 0, 255]);
        assert!(image.pixels[..8].iter().all(|p| *p == BACKGROUND));
        let outside = Rect {
            x: i32::MAX,
            y: i32::MAX,
            width: u32::MAX,
            height: u32::MAX,
            ..rect
        };
        assert!(outside.bounds().intersect(image.bounds()).is_none());
        assert!(Rect { width: 0, ..rect }
            .bounds()
            .intersect(image.bounds())
            .is_none());
    }

    #[test]
    fn overlap_uses_draw_order() {
        let rect = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            rgba: [255, 0, 0, 255],
        };
        let top = Rect {
            rgba: [0, 0, 255, 128],
            ..rect
        };
        let mut image = Image::new(1, 1);
        image.repaint(&[rect, top], image.bounds());
        assert_eq!(image.pixels[0], [127, 0, 128, 255]);
        image.repaint(&[top, rect], image.bounds());
        assert_eq!(image.pixels[0], [255, 0, 0, 255]);
    }

    #[test]
    fn damage_recomposes_layers_and_detects_incomplete_invalidation() {
        let (before_scene, after_scene) = fixtures();
        let before = Image::full(&before_scene);
        let expected = Image::full(&after_scene);
        let mut incremental = before.clone();
        let dirty = before_scene[1].bounds().union(after_scene[1].bounds());
        assert_eq!(incremental.repaint(&after_scene, dirty), 589);
        assert_eq!(compare(&expected, &incremental).mismatched_pixels, 0);
        let mut broken = before;
        broken.repaint(&after_scene, after_scene[1].bounds());
        assert!(compare(&expected, &broken).mismatched_pixels > 0);
    }

    #[test]
    fn recolor_without_movement_still_invalidates() {
        let (before, mut after) = fixtures();
        after[1] = Rect {
            rgba: [5, 15, 25, 200],
            ..before[1]
        };
        let mut image = Image::full(&before);
        image.repaint(&after, before[1].bounds());
        assert_eq!(compare(&Image::full(&after), &image).mismatched_pixels, 0);
    }
}
