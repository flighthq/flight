//! flight-compiler: target-native

//! Bulk transfer for retained shape commands (TS `shapeCommandBuffer.ts`).
// flight-lint: allow-file(f64) D1: command payloads preserve the canonical f64 path lane.

use crate::types::{ShapeCommandNumbers, ShapeCommandToken};
use flight_entity::Ref;
use flight_geometry::create_matrix;
use flight_texture::contract::Texture;
use std::sync::Arc;

fn count(value: f64, limit: usize) -> Option<usize> {
    (value >= 0.0 && value <= limit as f64 && value.fract() == 0.0).then_some(value as usize)
}

fn decode(mut data: &[f64], textures: &[Ref<Texture>]) -> Option<Vec<ShapeCommandToken>> {
    use ShapeCommandToken::*;
    let n = take_count(&mut data)?;
    let tags = data.split_off(..n)?;
    let mut tokens = Vec::new();
    for &tag in tags {
        tokens.push(match tag {
            0.0 => Null,
            1.0 => Boolean(count(*data.split_off_first()?, 1)? == 1),
            2.0 => Number(*data.split_off_first()?),
            3.0 => {
                let size = take_count(&mut data)?;
                let mut text = std::string::String::new();
                for &value in data.split_off(..size)? {
                    text.push(char::from_u32(count(value, 0x10ffff)? as u32)?);
                }
                String(text)
            }
            4.0 => {
                let size = take_count(&mut data)?;
                Numbers(ShapeCommandNumbers {
                    values: data.split_off(..size)?.to_vec(),
                })
            }
            5.0 => {
                let ([a, b, c, d, tx, ty], rest) = data.split_first_chunk::<6>()?;
                data = rest;
                Matrix(create_matrix(*a, *b, *c, *d, *tx, *ty))
            }
            6.0 => Texture(
                textures
                    .get(count(*data.split_off_first()?, textures.len())?)?
                    .clone(),
            ),
            _ => return None,
        });
    }
    (data.is_empty() && valid_commands(&tokens)).then_some(tokens)
}

/// Replaces out only for a complete buffer in write_shape_command_buffer format.
/// Each command starts with a string key and the number of arguments that follow.
pub fn read_shape_command_buffer(
    out: &mut Vec<ShapeCommandToken>,
    source: &[f64],
    textures: &[Ref<Texture>],
) -> bool {
    let Some(tokens) = decode(source, textures) else {
        return false;
    };
    *out = tokens;
    true
}

fn take_count(data: &mut &[f64]) -> Option<usize> {
    count(*data.split_off_first()?, data.len())
}

fn valid_commands(mut tokens: &[ShapeCommandToken]) -> bool {
    while !tokens.is_empty() {
        let [
            ShapeCommandToken::String(_),
            ShapeCommandToken::Number(n),
            rest @ ..,
        ] = tokens
        else {
            return false;
        };
        let Some(argc) = count(*n, rest.len()) else {
            return false;
        };
        tokens = &rest[argc..];
    }
    true
}

/// Writes token count, one tag per token, then consecutive payloads in double slots.
/// Tags: 0 null, 1 boolean (0/1), 2 number, 3 string (length + Unicode scalars),
/// 4 numbers (length + values), 5 matrix (a,b,c,d,tx,ty), 6 zero-based texture table index.
/// Returns required slots without modifying a short output, or 0 for invalid framing
/// or missing textures. Pass an empty output to measure.
pub fn write_shape_command_buffer(
    out: &mut [f64],
    source: &[ShapeCommandToken],
    textures: &[Ref<Texture>],
) -> usize {
    use ShapeCommandToken::*;
    if !valid_commands(source) {
        return 0;
    }
    let mut size = 1 + source.len();
    for token in source {
        size += match token {
            Null => 0,
            Boolean(_) | Number(_) => 1,
            String(text) => 1 + text.chars().count(),
            Numbers(list) => 1 + list.values.len(),
            Matrix(_) => 6,
            Texture(texture) => {
                if !textures.iter().any(|item| Arc::ptr_eq(item, texture)) {
                    return 0;
                }
                1
            }
        };
    }
    if out.len() < size {
        return size;
    }
    out[0] = source.len() as f64;
    let (tags, data) = out[1..].split_at_mut(source.len());
    let mut cursor = 0;
    let mut append = |values: &[f64]| {
        data[cursor..cursor + values.len()].copy_from_slice(values);
        cursor += values.len();
    };
    for (tag, token) in tags.iter_mut().zip(source) {
        *tag = match token {
            Null => 0.0,
            Boolean(value) => {
                append(&[f64::from(*value)]);
                1.0
            }
            Number(value) => {
                append(&[*value]);
                2.0
            }
            String(text) => {
                append(&[text.chars().count() as f64]);
                for ch in text.chars() {
                    append(&[ch as u32 as f64]);
                }
                3.0
            }
            Numbers(list) => {
                append(&[list.values.len() as f64]);
                append(&list.values);
                4.0
            }
            Matrix(m) => {
                append(&[m.a, m.b, m.c, m.d, m.tx, m.ty]);
                5.0
            }
            Texture(texture) => {
                let index = textures
                    .iter()
                    .position(|item| Arc::ptr_eq(item, texture))
                    .expect("texture resolved during measurement");
                append(&[index as f64]);
                6.0
            }
        };
    }
    size
}
