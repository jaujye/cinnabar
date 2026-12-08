//! Saves a box of the client's loaded world as a Bedrock `.mcstructure`, on the HorionRS mod's
//! `horionrs.save` cue `[x high, x low, y, z high, z low, size x, size y, size z]` (a
//! coordinate is `high * 65536 + low`). The file goes to the schematic folder beside the mod,
//! named by the time it was saved. Only the first block layer is written; unloaded cells are
//! saved as structure void so they leave the world unchanged when the structure is placed.

use std::{collections::HashMap, io, path::PathBuf};

use bevy::prelude::*;
use client_interaction::movement::PhysicsCollisionRegistries;
use client_shell::ui_resources::UiRuntimeResource;
use serde_json::Value;

use crate::{modding::ModCueFeed, runtime::world::ClientWorld};

const SAVE_CUE: &str = "horionrs.save";
/// The client block grid's side limit, which bounds what the mod could load back.
const MAX_SIDE: i32 = 384;
/// Cells saved at once, matching the mod's load limit.
const MAX_CELLS: i64 = 512 * 1024;

/// The last save request, so a cue repeated over several frames saves once.
#[derive(Resource, Default)]
struct LastSave(Option<[i32; 6]>);

pub(crate) fn configure(app: &mut App) {
    app.init_resource::<LastSave>().add_systems(Update, save_on_cue);
}

fn save_on_cue(
    time: Res<Time<bevy::time::Real>>,
    cues: Option<Res<ModCueFeed>>,
    mut last: ResMut<LastSave>,
    world: Option<Res<ClientWorld>>,
    registries: Option<Res<PhysicsCollisionRegistries>>,
    ui: Option<ResMut<UiRuntimeResource>>,
) {
    let request = cues
        .as_deref()
        .and_then(|feed| feed.0.iter().find(|cue| cue.name == SAVE_CUE))
        .and_then(|cue| decode(&cue.values));
    if request == last.0 {
        return;
    }
    last.0 = request;
    let Some(request) = request else {
        return;
    };
    let (Some(world), Some(registries)) = (world, registries) else {
        return;
    };
    let Some(stream) = world.stream.as_ref() else {
        return;
    };
    let authority = stream.authority();
    let mode = authority.network_id_mode();
    let dimension = stream.current_dimension();
    let palette = sim::PaletteWorld::new(
        authority.terrain(),
        registries.registry(mode),
        dimension,
        Default::default(),
    );
    let sampled = sample(request, |position| {
        let id = palette.primary_runtime_id(position).ok()?;
        Some((
            registries.block_identifier(mode, id)?.to_owned(),
            registries
                .block_canonical_state(mode, id)
                .unwrap_or("{}")
                .to_owned(),
        ))
    });
    let line = match write(&sampled, request) {
        Ok(path) => format!(
            "[HorionRS] 已儲存 {}",
            path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        ),
        Err(error) => format!("[HorionRS] 儲存失敗: {error}"),
    };
    if let Some(mut ui) = ui {
        let now = u64::try_from(time.elapsed().as_millis()).unwrap_or(u64::MAX);
        ui.push_local_chat_line(std::sync::Arc::from(line.as_str()), now);
    }
}

/// `[x, y, z, size x, size y, size z]` from a save cue, rejecting fractions and huge boxes.
fn decode(values: &[f32]) -> Option<[i32; 6]> {
    let whole = |v: f32| (v.fract() == 0.0 && v.abs() < 1.0e8).then_some(v as i64);
    let [xh, xl, y, zh, zl, sx, sy, sz] = *values.get(..8)? else {
        return None;
    };
    let x = whole(xh)? * 65536 + whole(xl)?;
    let z = whole(zh)? * 65536 + whole(zl)?;
    let size = [whole(sx)?, whole(sy)?, whole(sz)?];
    if size.iter().any(|s| !(1..=i64::from(MAX_SIDE)).contains(s))
        || size.iter().product::<i64>() > MAX_CELLS
    {
        return None;
    }
    Some([
        i32::try_from(x).ok()?,
        whole(y)? as i32,
        i32::try_from(z).ok()?,
        size[0] as i32,
        size[1] as i32,
        size[2] as i32,
    ])
}

/// A sampled box: palette of (identifier, canonical state) and one index per cell, or -1.
struct Sampled {
    palette: Vec<(String, String)>,
    indices: Vec<i32>,
}

/// Reads every cell in `.mcstructure` order, x outermost and z fastest.
fn sample(
    [x0, y0, z0, sx, sy, sz]: [i32; 6],
    mut block: impl FnMut([i32; 3]) -> Option<(String, String)>,
) -> Sampled {
    let mut palette = Vec::new();
    let mut lookup: HashMap<(String, String), i32> = HashMap::new();
    let mut indices = Vec::with_capacity((sx * sy * sz) as usize);
    for x in 0..sx {
        for y in 0..sy {
            for z in 0..sz {
                let index = match block([x0 + x, y0 + y, z0 + z]) {
                    Some(key) => *lookup.entry(key.clone()).or_insert_with(|| {
                        palette.push(key);
                        palette.len() as i32 - 1
                    }),
                    None => -1,
                };
                indices.push(index);
            }
        }
    }
    Sampled { palette, indices }
}

fn write(sampled: &Sampled, request: [i32; 6]) -> io::Result<PathBuf> {
    let folder = mod_host::user_files::folder()
        .ok_or_else(|| io::Error::other("schematics folder unavailable"))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let path = folder.join(format!("horionrs-{stamp}.mcstructure"));
    std::fs::write(&path, encode(sampled, request))?;
    Ok(path)
}

/// Little-endian NBT for a `.mcstructure`.
#[derive(Default)]
struct Nbt(Vec<u8>);

impl Nbt {
    fn tag(&mut self, kind: u8, name: &str) {
        self.0.push(kind);
        self.string(name);
    }
    fn string(&mut self, text: &str) {
        let bytes = text.as_bytes();
        let length = bytes.len().min(usize::from(u16::MAX));
        self.0.extend((length as u16).to_le_bytes());
        self.0.extend(&bytes[..length]);
    }
    fn int(&mut self, name: &str, value: i32) {
        self.tag(3, name);
        self.0.extend(value.to_le_bytes());
    }
    fn ints(&mut self, values: &[i32]) {
        self.0.push(3);
        self.0.extend((values.len() as i32).to_le_bytes());
        for value in values {
            self.0.extend(value.to_le_bytes());
        }
    }
    fn end(&mut self) {
        self.0.push(0);
    }
    /// A block state compound from canonical JSON `{"k":{"type":"int","value":3}}`.
    fn states(&mut self, json: &str) {
        self.tag(10, "states");
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(json) {
            for (key, entry) in map {
                let kind = entry.get("type").and_then(Value::as_str).unwrap_or("");
                let value = entry.get("value").unwrap_or(&entry);
                match (kind, value) {
                    ("byte", v) => {
                        self.tag(1, &key);
                        let b = v.as_i64().or_else(|| v.as_bool().map(i64::from)).unwrap_or(0);
                        self.0.push(b as u8);
                    }
                    ("string", Value::String(s)) => {
                        self.tag(8, &key);
                        self.string(s);
                    }
                    (_, Value::String(s)) => {
                        self.tag(8, &key);
                        self.string(s);
                    }
                    (_, v) => self.int(&key, v.as_i64().unwrap_or(0) as i32),
                }
            }
        }
        self.end();
    }
}

fn encode(sampled: &Sampled, [x, y, z, sx, sy, sz]: [i32; 6]) -> Vec<u8> {
    let mut n = Nbt::default();
    n.tag(10, "");
    n.int("format_version", 1);
    n.tag(9, "size");
    n.ints(&[sx, sy, sz]);
    n.tag(10, "structure");
    n.tag(9, "block_indices");
    n.0.push(9);
    n.0.extend(2i32.to_le_bytes());
    n.ints(&sampled.indices);
    n.ints(&vec![-1; sampled.indices.len()]);
    n.tag(9, "entities");
    n.0.push(10);
    n.0.extend(0i32.to_le_bytes());
    n.tag(10, "palette");
    n.tag(10, "default");
    n.tag(9, "block_palette");
    n.0.push(10);
    n.0.extend((sampled.palette.len() as i32).to_le_bytes());
    for (name, states) in &sampled.palette {
        n.tag(8, "name");
        n.string(name);
        n.states(states);
        n.int("version", 18_163_713);
        n.end();
    }
    n.tag(10, "block_position_data");
    n.end();
    n.end(); // default
    n.end(); // palette
    n.end(); // structure
    n.tag(9, "structure_world_origin");
    n.ints(&[x, y, z]);
    n.end(); // root
    n.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_save_cues() {
        let x = -70_000_i64;
        let (xh, xl) = (x.div_euclid(65536) as f32, x.rem_euclid(65536) as f32);
        assert_eq!(
            decode(&[xh, xl, -10.0, 0.0, 3.0, 4.0, 5.0, 6.0]),
            Some([-70_000, -10, 3, 4, 5, 6])
        );
        assert_eq!(decode(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0, 6.0]), None);
        assert_eq!(decode(&[0.0, 0.0, 0.0, 0.0, 0.0, 385.0, 1.0, 1.0]), None);
        assert_eq!(decode(&[0.0, 0.5, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]), None);
    }

    #[test]
    fn samples_in_structure_order_with_a_shared_palette() {
        let sampled = sample([10, 0, 20, 2, 1, 2], |[x, _, z]| {
            if (x, z) == (11, 21) {
                None
            } else {
                Some((format!("minecraft:{}", if x == 10 { "stone" } else { "dirt" }), "{}".into()))
            }
        });
        assert_eq!(sampled.palette.len(), 2);
        // x outer, z fastest: (10,20) (10,21) (11,20) (11,21).
        assert_eq!(sampled.indices, vec![0, 0, 1, -1]);
        let bytes = encode(&sampled, [10, 0, 20, 2, 1, 2]);
        assert_eq!(&bytes[..3], &[10, 0, 0]);
        let typed = r#"{"facing_direction":{"type":"int","value":3},"open_bit":{"type":"byte","value":1},"minecraft:cardinal_direction":{"type":"string","value":"east"}}"#;
        let mut n = Nbt::default();
        n.states(typed);
        // Compound tag, three entries, end.
        assert_eq!(n.0[0], 10);
        assert_eq!(*n.0.last().unwrap(), 0);
        assert!(n.0.windows(4).any(|w| w == b"east"));
    }
}
