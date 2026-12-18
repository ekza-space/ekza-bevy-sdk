//! Portable, data-only animation for a UV-mapped avatar display.
//! Decode once, upload the frames once, then sample with a monotonic clock.
//! No file references, shaders, scripts or network access are supported.
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "ekza.face.v1";
pub const EDGE: usize = 128;
pub const MAX_BYTES: usize = 16 * 1024;

/// A solid sRGB brush, its radius and an ordered path. A single point is a dot.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Stroke([u8; 3], u8, Vec<[u8; 2]>);

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Frame {
    ms: u16,
    strokes: Vec<Stroke>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    schema: String,
    name: String,
    background: [u8; 3],
    frames: Vec<Frame>,
}

/// Validated animation. Frame indices are always in document order.
#[derive(Debug)]
pub struct FaceAnimation {
    document: Document,
    duration: u64,
}

impl FaceAnimation {
    pub fn from_json(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() > MAX_BYTES {
            return Err("oversized face");
        }
        let document: Document = serde_json::from_slice(bytes).map_err(|_| "invalid face JSON")?;
        if document.schema != SCHEMA
            || !(1..=32).contains(&document.name.len())
            || document.name.trim() != document.name
            || !document
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b" -_".contains(&b))
            || !document.name.bytes().any(|b| b.is_ascii_alphanumeric())
            || !(2..=16).contains(&document.frames.len())
        {
            return Err("invalid face metadata");
        }
        let mut duration = 0;
        for frame in &document.frames {
            duration += u64::from(frame.ms);
            if !(100..=2000).contains(&frame.ms)
                || duration > 10000
                || !(1..=48).contains(&frame.strokes.len())
                || frame.strokes.iter().map(|s| s.2.len()).sum::<usize>() > 256
            {
                return Err("invalid face frame");
            }
            for Stroke(_, radius, path) in &frame.strokes {
                if !(1..=12).contains(radius)
                    || path.is_empty()
                    || path.iter().flatten().any(|&v| v as usize >= EDGE)
                {
                    return Err("invalid brush or coordinates");
                }
            }
        }
        if document
            .frames
            .iter()
            .all(|f| f.strokes == document.frames[0].strokes)
        {
            return Err("face must animate");
        }
        Ok(Self { document, duration })
    }

    pub fn name(&self) -> &str {
        &self.document.name
    }
    pub fn frame_count(&self) -> usize {
        self.document.frames.len()
    }
    pub fn duration_ms(&self) -> u64 {
        self.duration
    }

    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(&self.document).expect("serializable face")
    }

    pub fn frame_index(&self, elapsed_ms: u64) -> usize {
        let mut offset = elapsed_ms % self.duration;
        for (i, f) in self.document.frames.iter().enumerate() {
            if offset < u64::from(f.ms) {
                return i;
            }
            offset -= u64::from(f.ms);
        }
        unreachable!("validated duration")
    }

    /// Rasterize one frame to opaque sRGB RGBA8, top row first.
    pub fn rgba(&self, index: usize) -> Option<Vec<u8>> {
        let frame = self.document.frames.get(index)?;
        let [r, g, b] = self.document.background;
        let mut pixels = [r, g, b, 255].repeat(EDGE * EDGE);
        // Union segments before compositing. A dense curve should have the same
        // brightness at its joins as a two-point line.
        let mut distances = vec![f32::MAX; EDGE * EDGE];
        for Stroke(rgb, radius, path) in &frame.strokes {
            distances.fill(f32::MAX);
            let radius = f32::from(*radius);
            let margin = radius + 9.;
            for (i, &[x, y]) in path.iter().enumerate() {
                let [u, v] = path[i.saturating_sub(1)];
                let (x, y, u, v) = (x as f32, y as f32, u as f32, v as f32);
                let (dx, dy) = (x - u, y - v);
                let length2 = (dx * dx + dy * dy).max(1.);
                for row in
                    (y.min(v) - margin) as usize..=((y.max(v) + margin) as usize).min(EDGE - 1)
                {
                    for col in
                        (x.min(u) - margin) as usize..=((x.max(u) + margin) as usize).min(EDGE - 1)
                    {
                        let (a, b) = (col as f32 - u, row as f32 - v);
                        let t = ((a * dx + b * dy) / length2).clamp(0., 1.);
                        let d2 = (a - dx * t).powi(2) + (b - dy * t).powi(2);
                        let nearest = &mut distances[row * EDGE + col];
                        *nearest = nearest.min(d2);
                    }
                }
            }
            for (pixel, &d2) in pixels.chunks_exact_mut(4).zip(&distances) {
                if d2 >= margin * margin {
                    continue;
                }
                let d = d2.sqrt() - radius;
                let glow = 0.30 * (1. - d.max(0.) / 9.).powi(3);
                let alpha = (0.5 - d).clamp(0., 1.);
                for (channel, &src) in pixel.iter_mut().zip(rgb) {
                    let lit = (*channel as f32 + glow * src as f32).min(255.);
                    *channel = (lit + (src as f32 - lit) * alpha).round() as u8;
                }
            }
        }
        Some(pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn valid() -> Value {
        json!({"schema":SCHEMA, "name":"Wink", "background":[8,3,16],
            "frames":[{"ms":200,"strokes":[[[255,10,50],2,[[0,0],[127,127]]]]},
                    {"ms":400,"strokes":[[[2,3,4],3,[[65,40]]]]}]})
    }
    fn load(v: Value) -> Result<FaceAnimation, &'static str> {
        FaceAnimation::from_json(&serde_json::to_vec(&v).unwrap())
    }
    #[test]
    fn nonuniform_loop_and_clipped_brush() {
        let a = load(valid()).unwrap();
        assert_eq!(a.duration_ms(), 600);
        assert_eq!(
            [0, 199, 200, 599, 600, u64::MAX].map(|ms| a.frame_index(ms)),
            [0, 0, 1, 1, 0, 0]
        );
        let image = a.rgba(0).unwrap();
        assert_eq!(image.len(), 128 * 128 * 4);
        assert_eq!(&image[..4], &[255, 10, 50, 255]);
        assert_eq!(&image[image.len() - 4..], &[255, 10, 50, 255]);
        assert_eq!(&image[4 * 90..4 * 91], &[8, 3, 16, 255]);
        assert_ne!(a.rgba(0), a.rgba(1));
        assert!(a.rgba(2).is_none());
        assert_eq!(
            FaceAnimation::from_json(&a.to_json()).unwrap().name(),
            "Wink"
        );
    }
    #[test]
    fn rejects_invalid_and_excessive_input() {
        for (path, bad) in [
            ("/schema", json!("v2")),
            ("/name", json!("../path")),
            ("/frames/0/ms", json!(0)),
            ("/frames/0/strokes/0/1", json!(13)),
            ("/frames/0/strokes/0/2", json!([[128, 0]])),
            ("/frames/0/strokes/0/2", json!(vec![[1, 2]; 257])),
            ("/frames/1/strokes", valid()["frames"][0]["strokes"].clone()),
            ("/frames", json!(vec![valid()["frames"][0].clone(); 17])),
        ] {
            let mut v = valid();
            *v.pointer_mut(path).unwrap() = bad;
            assert!(load(v).is_err(), "{path}");
        }
        let mut v = valid();
        v["frames"][0]["url"] = json!("file:private");
        assert!(load(v).is_err());
        assert!(FaceAnimation::from_json(&vec![b' '; MAX_BYTES + 1]).is_err());
    }
}
