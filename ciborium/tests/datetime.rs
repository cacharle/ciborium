// SPDX-License-Identifier: Apache-2.0

#![cfg(feature = "chrono")]

extern crate alloc;

use chrono::{DateTime, Utc};
use ciborium::{de::from_reader, ser::into_writer};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Event {
    #[serde(with = "ciborium::tag::datetime::epoch")]
    at: DateTime<Utc>,
}

fn roundtrip(at: DateTime<Utc>) {
    let event = Event { at };
    let mut encoded = Vec::new();
    into_writer(&event, &mut encoded).unwrap();
    let decoded: Event = from_reader(&encoded[..]).unwrap();
    assert_eq!(event, decoded);
}

#[test]
fn epoch_roundtrip() {
    roundtrip(DateTime::from_timestamp_nanos(0));
    roundtrip(DateTime::from_timestamp_nanos(1_700_000_000_000_000_000));
    roundtrip(DateTime::from_timestamp_nanos(-1_000_000_000));
}

#[test]
fn epoch_is_tag_1() {
    // {"at": 1(0.0)} -> map(1) "at" tag(1) float(0.0)
    let event = Event {
        at: DateTime::from_timestamp_nanos(0),
    };
    let mut encoded = Vec::new();
    into_writer(&event, &mut encoded).unwrap();
    // a1 6261 74 (map, key "at") then c1 (tag 1) f9 0000 (half-float 0.0)
    assert_eq!(hex::encode(&encoded), "a16261 74c1f90000".replace(' ', ""));
}

#[test]
fn decode_integer_epoch() {
    // map(1) "at" tag(1) positive(1700000000)
    let bytes = hex::decode("a1626174c11a6553f100").unwrap();
    let decoded: Event = from_reader(&bytes[..]).unwrap();
    assert_eq!(decoded.at, DateTime::from_timestamp_nanos(1_700_000_000 * 1_000_000_000));
}

#[test]
fn reject_wrong_tag() {
    // map(1) "at" tag(0) text "..." -- tag 0 instead of 1
    let bytes = hex::decode("a1626174c06474657374").unwrap();
    let result: Result<Event, _> = from_reader(&bytes[..]);
    assert!(result.is_err());
}
