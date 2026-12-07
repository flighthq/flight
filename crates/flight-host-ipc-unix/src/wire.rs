use std::io;

use flight_entity::contract::{
    FlightError, FlightErrorKind, get_flight_error_kind_string, parse_flight_error_kind,
};
use flight_ipc::contract::{IpcArguments, IpcInvokeResult};
use serde_json::Value;

pub(crate) const MAX_FRAME_BYTES: usize = 1024 * 1024;

pub(crate) enum WireFrame {
    Message(String, Vec<Value>),
    Invoke(u64, String, Vec<Value>),
    Reply(u64, Result<Value, FlightError>),
}

pub(crate) fn decode_frame(bytes: &[u8], invoke_enabled: bool) -> io::Result<WireFrame> {
    let invalid = || io::Error::from(io::ErrorKind::InvalidData);
    if !invoke_enabled {
        let (channel, args) = serde_json::from_slice(bytes)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        return Ok(WireFrame::Message(channel, args));
    }
    let values: Vec<Value> = serde_json::from_slice(bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    if values.len() == 2 {
        let (channel, args) = serde_json::from_value(Value::Array(values))
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        return Ok(WireFrame::Message(channel, args));
    }
    let [
        Value::String(tag),
        Value::String(id),
        discriminator,
        payload,
    ]: [Value; 4] = values.try_into().map_err(|_| invalid())?
    else {
        return Err(invalid());
    };
    let numeric_id: u64 = id.parse().map_err(|_| invalid())?;
    if numeric_id == 0 || numeric_id.to_string() != id {
        return Err(invalid());
    }
    match (tag.as_str(), discriminator, payload) {
        ("invoke", Value::String(channel), Value::Array(args)) => {
            Ok(WireFrame::Invoke(numeric_id, channel, args))
        }
        ("reply", Value::Bool(true), result) => Ok(WireFrame::Reply(numeric_id, Ok(result))),
        ("reply", Value::Bool(false), Value::Array(error)) => {
            let [Value::String(kind), Value::String(message)]: [Value; 2] =
                error.try_into().map_err(|_| invalid())?
            else {
                return Err(invalid());
            };
            let kind = parse_flight_error_kind(&kind).ok_or_else(invalid)?;
            Ok(WireFrame::Reply(
                numeric_id,
                Err(FlightError { kind, message }),
            ))
        }
        _ => Err(invalid()),
    }
}

pub(crate) fn encode_invoke(id: u64, channel: &str, args: Vec<Value>) -> io::Result<Vec<u8>> {
    let frame =
        serde_json::to_vec(&("invoke", id.to_string(), channel, args)).map_err(io::Error::other)?;
    finish_frame(frame)
}

pub(crate) fn encode_reply(id: u64, result: IpcInvokeResult) -> io::Result<Vec<u8>> {
    let result = match result {
        Ok(None) => Ok(Value::Null),
        Ok(Some(value)) => value
            .downcast::<Value>()
            .map(|value| *value)
            .map_err(|_| FlightError {
                kind: FlightErrorKind::TypeError,
                message: "Unix IPC handler result must be JSON".to_string(),
            }),
        Err(error) => Err(error),
    };
    let id = id.to_string();
    let frame = match result {
        Ok(value) => serde_json::to_vec(&("reply", &id, true, value)),
        Err(error) => serde_json::to_vec(&(
            "reply",
            &id,
            false,
            (get_flight_error_kind_string(error.kind), error.message),
        )),
    }
    .map_err(io::Error::other)?;
    if frame.len() <= MAX_FRAME_BYTES {
        return finish_frame(frame);
    }
    let fallback = serde_json::to_vec(&(
        "reply",
        &id,
        false,
        ("RangeError", "Unix IPC reply exceeds the frame limit"),
    ))
    .map_err(io::Error::other)?;
    finish_frame(fallback)
}

fn finish_frame(mut frame: Vec<u8>) -> io::Result<Vec<u8>> {
    if frame.len() > MAX_FRAME_BYTES {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    frame.push(b'\n');
    Ok(frame)
}

pub(crate) fn from_json_arguments(arguments: Vec<Value>) -> IpcArguments {
    arguments.into_iter().map(from_json_value).collect()
}

pub(crate) fn from_json_value(value: Value) -> flight_entity::contract::AnySlot {
    (!value.is_null()).then(|| Box::new(value) as Box<dyn std::any::Any + Send + Sync>)
}

pub(crate) fn into_json_arguments(arguments: IpcArguments) -> io::Result<Vec<Value>> {
    arguments
        .into_iter()
        .map(|argument| match argument {
            None => Ok(Value::Null),
            Some(value) => value
                .downcast::<Value>()
                .map(|value| *value)
                .map_err(|_| io::ErrorKind::InvalidInput.into()),
        })
        .collect()
}
