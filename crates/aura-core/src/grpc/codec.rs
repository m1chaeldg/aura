//! gRPC length-prefixed framing and dynamic Protobuf wire encoder/decoder.

use super::schema::{ProtoField, ProtoSchema};
use anyhow::{anyhow, Result};
use serde_json::{Map, Value};

pub fn frame_grpc_message(msg: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + msg.len());
    out.push(0u8);
    out.extend_from_slice(&(msg.len() as u32).to_be_bytes());
    out.extend_from_slice(msg);
    out
}

const MAX_PROTOBUF_DEPTH: usize = 64;

fn read_fixed_bytes<const N: usize>(bytes: &[u8], pos: &mut usize, label: &str) -> Result<[u8; N]> {
    let end = pos
        .checked_add(N)
        .filter(|&e| e <= bytes.len())
        .ok_or_else(|| anyhow!("Truncated {label} protobuf field"))?;
    let arr: [u8; N] = bytes[*pos..end]
        .try_into()
        .map_err(|_| anyhow!("Truncated {label} protobuf field"))?;
    *pos = end;
    Ok(arr)
}

fn read_len_delimited<'a>(bytes: &'a [u8], pos: &mut usize) -> Result<&'a [u8]> {
    let len_u64 = read_varint(bytes, pos)?;
    let len = usize::try_from(len_u64)
        .map_err(|_| anyhow!("Truncated length-delimited protobuf field"))?;
    let end = pos
        .checked_add(len)
        .filter(|&e| e <= bytes.len())
        .ok_or_else(|| anyhow!("Truncated length-delimited protobuf field"))?;
    let slice = &bytes[*pos..end];
    *pos = end;
    Ok(slice)
}

pub fn unframe_grpc_messages(framed: &[u8]) -> Result<Vec<Vec<u8>>> {
    let mut messages = Vec::new();
    let mut idx = 0usize;
    while idx < framed.len() {
        let header_end = idx
            .checked_add(5)
            .filter(|&e| e <= framed.len())
            .ok_or_else(|| anyhow!("Incomplete gRPC frame header"))?;
        if framed[idx] != 0 {
            return Err(anyhow!("Compressed gRPC frames are not supported"));
        }
        let len = u32::from_be_bytes([
            framed[idx + 1],
            framed[idx + 2],
            framed[idx + 3],
            framed[idx + 4],
        ]) as usize;
        idx = header_end;
        let payload_end = idx
            .checked_add(len)
            .filter(|&e| e <= framed.len())
            .ok_or_else(|| anyhow!("Truncated gRPC frame payload"))?;
        messages.push(framed[idx..payload_end].to_vec());
        idx = payload_end;
    }
    Ok(messages)
}

pub(super) fn write_varint(buf: &mut Vec<u8>, mut val: u64) {
    loop {
        let mut b = (val & 0x7f) as u8;
        val >>= 7;
        if val != 0 {
            b |= 0x80;
        }
        buf.push(b);
        if val == 0 {
            break;
        }
    }
}

pub(super) fn read_varint(buf: &[u8], pos: &mut usize) -> Result<u64> {
    let mut result = 0u64;
    let mut shift = 0u32;
    while *pos < buf.len() {
        let b = buf[*pos];
        *pos += 1;
        result |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            return Ok(result);
        }
        shift += 7;
        if shift >= 64 {
            return Err(anyhow!("Malformed protobuf varint"));
        }
    }
    Err(anyhow!("Unexpected EOF reading varint"))
}

fn zigzag32(n: i32) -> u64 {
    ((n << 1) ^ (n >> 31)) as u32 as u64
}

fn zigzag64(n: i64) -> u64 {
    ((n << 1) ^ (n >> 63)) as u64
}

pub fn encode_json_to_protobuf(
    schema: &ProtoSchema,
    message_name: &str,
    val: &Value,
) -> Result<Vec<u8>> {
    let msg = schema
        .resolve_message(message_name)
        .ok_or_else(|| anyhow!("Message '{message_name}' not found in proto schema"))?;
    let obj = val
        .as_object()
        .ok_or_else(|| anyhow!("Protobuf payload must be a JSON object"))?;

    let mut out = Vec::new();
    for field in &msg.fields {
        let Some(fval) = obj.get(&field.name) else {
            continue;
        };
        if fval.is_null() {
            continue;
        }
        if field.is_map {
            if let Some(map_obj) = fval.as_object() {
                for (mk, mv) in map_obj {
                    let mut entry = Vec::new();
                    encode_typed_field(
                        schema,
                        1,
                        field.map_key_type.as_deref().unwrap_or("string"),
                        &Value::String(mk.clone()),
                        &mut entry,
                    )?;
                    encode_typed_field(
                        schema,
                        2,
                        field.map_val_type.as_deref().unwrap_or("string"),
                        mv,
                        &mut entry,
                    )?;
                    write_varint(&mut out, ((field.number as u64) << 3) | 2);
                    write_varint(&mut out, entry.len() as u64);
                    out.extend_from_slice(&entry);
                }
            }
        } else if field.is_repeated {
            if let Some(arr) = fval.as_array() {
                for item in arr {
                    encode_typed_field(schema, field.number, &field.field_type, item, &mut out)?;
                }
            }
        } else {
            encode_typed_field(schema, field.number, &field.field_type, fval, &mut out)?;
        }
    }
    Ok(out)
}

fn encode_typed_field(
    schema: &ProtoSchema,
    number: u32,
    ftype: &str,
    val: &Value,
    out: &mut Vec<u8>,
) -> Result<()> {
    match ftype {
        "string" => {
            let s = val
                .as_str()
                .map(ToString::to_string)
                .unwrap_or_else(|| val.to_string());
            write_varint(out, ((number as u64) << 3) | 2);
            write_varint(out, s.len() as u64);
            out.extend_from_slice(s.as_bytes());
        }
        "bytes" => {
            let bytes = val.as_str().unwrap_or("").as_bytes();
            write_varint(out, ((number as u64) << 3) | 2);
            write_varint(out, bytes.len() as u64);
            out.extend_from_slice(bytes);
        }
        "bool" => {
            let b = val.as_bool().unwrap_or(false);
            write_varint(out, (number as u64) << 3);
            write_varint(out, if b { 1 } else { 0 });
        }
        "int32" | "int64" => {
            let n = val.as_i64().unwrap_or(0);
            write_varint(out, (number as u64) << 3);
            write_varint(out, n as u64);
        }
        "uint32" | "uint64" => {
            let n = val.as_u64().unwrap_or(0);
            write_varint(out, (number as u64) << 3);
            write_varint(out, n);
        }
        "sint32" => {
            let n = val.as_i64().unwrap_or(0) as i32;
            write_varint(out, (number as u64) << 3);
            write_varint(out, zigzag32(n));
        }
        "sint64" => {
            let n = val.as_i64().unwrap_or(0);
            write_varint(out, (number as u64) << 3);
            write_varint(out, zigzag64(n));
        }
        "fixed32" | "sfixed32" => {
            let n = val.as_i64().unwrap_or(0) as i32;
            write_varint(out, ((number as u64) << 3) | 5);
            out.extend_from_slice(&n.to_le_bytes());
        }
        "float" => {
            let n = val.as_f64().unwrap_or(0.0) as f32;
            write_varint(out, ((number as u64) << 3) | 5);
            out.extend_from_slice(&n.to_le_bytes());
        }
        "fixed64" | "sfixed64" => {
            let n = val.as_i64().unwrap_or(0);
            write_varint(out, ((number as u64) << 3) | 1);
            out.extend_from_slice(&n.to_le_bytes());
        }
        "double" => {
            let n = val.as_f64().unwrap_or(0.0);
            write_varint(out, ((number as u64) << 3) | 1);
            out.extend_from_slice(&n.to_le_bytes());
        }
        _ => {
            if let Some(en) = schema.resolve_enum(ftype) {
                let enum_num = if let Some(n) = val.as_i64() {
                    n as i32
                } else if let Some(s) = val.as_str() {
                    en.values
                        .iter()
                        .find(|(name, _)| name == s)
                        .map(|(_, num)| *num)
                        .unwrap_or(0)
                } else {
                    0
                };
                write_varint(out, (number as u64) << 3);
                write_varint(out, enum_num as u64);
            } else if schema.resolve_message(ftype).is_some() {
                let nested = encode_json_to_protobuf(schema, ftype, val)?;
                write_varint(out, ((number as u64) << 3) | 2);
                write_varint(out, nested.len() as u64);
                out.extend_from_slice(&nested);
            }
        }
    }
    Ok(())
}

pub fn decode_protobuf_to_json(
    schema: &ProtoSchema,
    message_name: &str,
    bytes: &[u8],
) -> Result<Value> {
    decode_protobuf_to_json_with_depth(schema, message_name, bytes, 0)
}

fn decode_protobuf_to_json_with_depth(
    schema: &ProtoSchema,
    message_name: &str,
    bytes: &[u8],
    depth: usize,
) -> Result<Value> {
    if depth >= MAX_PROTOBUF_DEPTH {
        return Err(anyhow!(
            "Protobuf message exceeds maximum nesting depth ({MAX_PROTOBUF_DEPTH})"
        ));
    }
    let msg = schema
        .resolve_message(message_name)
        .ok_or_else(|| anyhow!("Message '{message_name}' not found in proto schema"))?;

    let mut obj = Map::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let tag = read_varint(bytes, &mut pos)?;
        let field_num = (tag >> 3) as u32;
        let wire_type = (tag & 0x7) as u8;
        let field_opt = msg.fields.iter().find(|f| f.number == field_num);

        let raw_val = match wire_type {
            0 => {
                let v = read_varint(bytes, &mut pos)?;
                match field_opt.map(|f| f.field_type.as_str()) {
                    Some("bool") => Value::Bool(v != 0),
                    Some("sint32") => {
                        let u = v as u32;
                        Value::from(((u >> 1) as i32) ^ (-((u & 1) as i32)))
                    }
                    Some("sint64") => Value::from(((v >> 1) as i64) ^ (-((v & 1) as i64))),
                    Some("int32") => Value::from(v as i32),
                    Some("int64") => Value::from(v as i64),
                    Some(t) => {
                        if let Some(en) = schema.resolve_enum(t) {
                            en.values
                                .iter()
                                .find(|(_, num)| *num == v as i32)
                                .map(|(name, _)| Value::String(name.clone()))
                                .unwrap_or_else(|| Value::from(v as i32))
                        } else {
                            Value::from(v)
                        }
                    }
                    None => Value::from(v),
                }
            }
            1 => {
                let arr = read_fixed_bytes::<8>(bytes, &mut pos, "64-bit")?;
                match field_opt.map(|f| f.field_type.as_str()) {
                    Some("double") => Value::from(f64::from_le_bytes(arr)),
                    _ => Value::from(i64::from_le_bytes(arr)),
                }
            }
            2 => {
                let slice = read_len_delimited(bytes, &mut pos)?;
                match field_opt {
                    Some(f) if f.is_map => {
                        if let Some((mk, mv)) = decode_map_entry(schema, f, slice, depth + 1)? {
                            let entry_map = obj
                                .entry(f.name.clone())
                                .or_insert_with(|| Value::Object(Map::new()));
                            if let Value::Object(m) = entry_map {
                                m.insert(mk, mv);
                            }
                            continue;
                        }
                        Value::Null
                    }
                    Some(f) if f.field_type == "string" || f.field_type == "bytes" => {
                        Value::String(String::from_utf8_lossy(slice).to_string())
                    }
                    Some(f) if schema.resolve_message(&f.field_type).is_some() => {
                        decode_protobuf_to_json_with_depth(schema, &f.field_type, slice, depth + 1)?
                    }
                    _ => Value::String(String::from_utf8_lossy(slice).to_string()),
                }
            }
            5 => {
                let arr = read_fixed_bytes::<4>(bytes, &mut pos, "32-bit")?;
                match field_opt.map(|f| f.field_type.as_str()) {
                    Some("float") => Value::from(f32::from_le_bytes(arr)),
                    _ => Value::from(i32::from_le_bytes(arr)),
                }
            }
            other => return Err(anyhow!("Unsupported protobuf wire type {other}")),
        };

        if let Some(f) = field_opt {
            if f.is_repeated {
                let arr = obj
                    .entry(f.name.clone())
                    .or_insert_with(|| Value::Array(Vec::new()));
                if let Value::Array(vec) = arr {
                    vec.push(raw_val);
                }
            } else {
                obj.insert(f.name.clone(), raw_val);
            }
        } else {
            obj.insert(format!("field_{field_num}"), raw_val);
        }
    }

    Ok(Value::Object(obj))
}

fn decode_map_entry(
    schema: &ProtoSchema,
    field: &ProtoField,
    bytes: &[u8],
    depth: usize,
) -> Result<Option<(String, Value)>> {
    let mut k = None;
    let mut v = None;
    let mut pos = 0usize;
    while pos < bytes.len() {
        let tag = read_varint(bytes, &mut pos)?;
        let fnum = (tag >> 3) as u32;
        let wire = (tag & 0x7) as u8;
        match (fnum, wire) {
            (1, 2) => {
                let slice = read_len_delimited(bytes, &mut pos)?;
                k = Some(String::from_utf8_lossy(slice).to_string());
            }
            (2, 2) => {
                let slice = read_len_delimited(bytes, &mut pos)?;
                let vt = field.map_val_type.as_deref().unwrap_or("string");
                if schema.resolve_message(vt).is_some() {
                    v = Some(decode_protobuf_to_json_with_depth(
                        schema,
                        vt,
                        slice,
                        depth + 1,
                    )?);
                } else {
                    v = Some(Value::String(String::from_utf8_lossy(slice).to_string()));
                }
            }
            (2, 0) => {
                let n = read_varint(bytes, &mut pos)?;
                v = Some(Value::from(n as i64));
            }
            (_, 0) => {
                let _ = read_varint(bytes, &mut pos)?;
            }
            (_, 2) => {
                let _ = read_len_delimited(bytes, &mut pos)?;
            }
            _ => break,
        }
    }
    Ok(k.map(|key| (key, v.unwrap_or(Value::Null))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grpc::schema::{ProtoMessage, ProtoSchema};

    fn test_schema_with_self_ref() -> ProtoSchema {
        let mut schema = ProtoSchema::default();
        schema.messages.insert(
            "Node".to_string(),
            ProtoMessage {
                name: "Node".to_string(),
                full_name: "Node".to_string(),
                fields: vec![
                    ProtoField {
                        name: "name".to_string(),
                        number: 1,
                        field_type: "string".to_string(),
                        is_repeated: false,
                        is_map: false,
                        map_key_type: None,
                        map_val_type: None,
                    },
                    ProtoField {
                        name: "child".to_string(),
                        number: 2,
                        field_type: "Node".to_string(),
                        is_repeated: false,
                        is_map: false,
                        map_key_type: None,
                        map_val_type: None,
                    },
                    ProtoField {
                        name: "labels".to_string(),
                        number: 3,
                        field_type: "map<string, string>".to_string(),
                        is_repeated: false,
                        is_map: true,
                        map_key_type: Some("string".to_string()),
                        map_val_type: Some("string".to_string()),
                    },
                ],
            },
        );
        schema
    }

    #[test]
    fn decode_rejects_overflowing_varint_length_without_panic() {
        let schema = test_schema_with_self_ref();
        // Field 1, wire type 2 (0x0a), varint length = u64::MAX (0xff * 9, 0x01)
        let bytes = [
            0x0a, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
        ];
        let res = decode_protobuf_to_json(&schema, "Node", &bytes);
        assert!(
            res.is_err(),
            "overflowing length must return Err, not panic"
        );
    }

    #[test]
    fn decode_map_entry_rejects_truncated_length_without_panic() {
        let schema = test_schema_with_self_ref();
        // Field 3 (labels map), wire type 2 -> tag (3<<3)|2 = 0x1a, outer len = 4,
        // inner key field 1 wire type 2 (0x0a), inner len = 100 (truncated)
        let bytes = [0x1a, 0x04, 0x0a, 0x64, b'a', b'b'];
        let res = decode_protobuf_to_json(&schema, "Node", &bytes);
        assert!(res.is_err(), "truncated map key must return Err, not panic");
    }

    #[test]
    fn decode_rejects_excessive_nesting_depth_without_stack_overflow() {
        let schema = test_schema_with_self_ref();
        // Build 80 levels of nested Node.child (field 2, wire type 2 -> 0x12)
        let mut bytes = Vec::new();
        for _ in 0..80 {
            let mut wrapped = Vec::with_capacity(bytes.len() + 3);
            wrapped.push(0x12);
            write_varint(&mut wrapped, bytes.len() as u64);
            wrapped.extend_from_slice(&bytes);
            bytes = wrapped;
        }
        let res = decode_protobuf_to_json(&schema, "Node", &bytes);
        assert!(res.is_err(), "deeply nested message must return Err");
    }
}
