use bytes::Bytes;
use mcode_casino::frame::{Dir, Frame, Opcode};
use mcode_casino::proto::schema::{FieldType, Schema, luhn};
use mcode_casino::proto::sniff::{Format, sniff, sniff_all};
use mcode_casino::proto::wire::{self, Edit};

fn pb_varint(id: u32, v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    wire::write_varint(&mut out, u64::from(id) << 3);
    wire::write_varint(&mut out, v);
    out
}

fn pb_bytes(id: u32, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    wire::write_varint(&mut out, (u64::from(id) << 3) | 2);
    wire::write_varint(&mut out, body.len() as u64);
    out.extend_from_slice(body);
    out
}

fn cat(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.iter().flatten().copied().collect()
}

#[test]
fn sniff_identifies_json_msgpack_and_protobuf() {
    assert_eq!(sniff(br#"{"balance":10,"win":2}"#).format, Format::Json);
    assert_eq!(sniff(&[0x82, 0xa1, 0x78, 0x01]).format, Format::Msgpack);
    let pb = cat(&[pb_varint(1, 5000), pb_bytes(2, b"round-42")]);
    assert_eq!(sniff(&pb).format, Format::Protobuf);
}

#[test]
fn sniff_custom_bin_when_op_len_frames_repeat() {
    let mut bytes = Vec::new();
    for i in 0..3u16 {
        bytes.extend_from_slice(&i.to_be_bytes());
        bytes.extend_from_slice(&4u16.to_be_bytes());
        bytes.extend_from_slice(&[0xde, 0xad, 0xbe, 0xef]);
    }
    let formats: Vec<Format> = sniff_all(&bytes).into_iter().map(|g| g.format).collect();
    assert!(formats.contains(&Format::CustomBin), "{formats:?}");
}

#[test]
fn parse_reports_offsets_and_types() {
    let pb = cat(&[pb_varint(1, 5000), pb_bytes(2, b"abc"), pb_varint(3, 7)]);
    let fields = wire::parse(&pb).unwrap();
    assert_eq!(fields.len(), 3);
    assert_eq!(fields[0].id, 1);
    assert_eq!(fields[0].wire, wire::Wire::Varint);
    assert_eq!(fields[0].varint, Some(5000));
    assert_eq!(fields[1].wire, wire::Wire::Len);
    assert_eq!(&pb[fields[1].value.clone()], b"abc");
}

#[test]
fn rebuild_keeps_order_and_fixes_lengths() {
    let inner = pb_varint(1, 9);
    let pb = cat(&[
        pb_varint(1, 100),
        pb_bytes(2, b"abc"),
        pb_bytes(3, &inner),
        pb_varint(4, 1),
    ]);
    // 100 -> 40000 changes the varint width from 1 byte to 3.
    let out = wire::rebuild(
        &pb,
        &[Edit {
            path: vec![1],
            value: 40000,
        }],
    )
    .unwrap();
    let fields = wire::parse(&out).unwrap();
    let ids: Vec<u32> = fields.iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![1, 2, 3, 4]);
    assert_eq!(fields[0].varint, Some(40000));
    assert_eq!(&out[fields[1].value.clone()], b"abc");
    assert!(fields[2].children.is_some());
}

#[test]
fn rebuild_edits_nested_field() {
    let inner = cat(&[pb_varint(1, 9), pb_varint(2, 10)]);
    let pb = cat(&[pb_varint(7, 1), pb_bytes(3, &inner)]);
    let out = wire::rebuild(
        &pb,
        &[Edit {
            path: vec![3, 2],
            value: 1_000_000,
        }],
    )
    .unwrap();
    let fields = wire::parse(&out).unwrap();
    let nested = fields.iter().find(|f| f.id == 3).unwrap();
    let kids = nested.children.as_ref().unwrap();
    assert_eq!(
        kids.iter().find(|f| f.id == 2).unwrap().varint,
        Some(1_000_000)
    );
}

fn s2c(ts: u64, balance: u64, round: &[u8], conn: u32) -> Frame {
    Frame::new(
        Dir::S2c,
        ts,
        Opcode::Binary,
        Bytes::from(cat(&[pb_varint(1, balance), pb_bytes(2, round)])),
        conn,
    )
}

fn c2s(ts: u64, round: &[u8], conn: u32) -> Frame {
    Frame::new(
        Dir::C2s,
        ts,
        Opcode::Binary,
        Bytes::from(cat(&[pb_bytes(2, round), pb_varint(5, 1)])),
        conn,
    )
}

#[test]
fn settle_needs_round_id_and_stability() {
    let mut schema = Schema::default();
    let round = b"round-0042";
    for i in 0..12 {
        schema.observe(&s2c(i * 10, 5000, round, 0));
    }
    // Two matching c2s inside the window vote the round field in.
    schema.observe(&c2s(200, round, 0));
    schema.observe(&s2c(210, 5000, round, 0));
    schema.observe(&c2s(220, round, 0));
    schema.observe(&s2c(230, 5000, round, 0));
    assert_eq!(schema.labels.round, Some(2), "round_id labelled");

    schema.observe(&c2s(250, round, 0));
    let out = schema.observe(&s2c(260, 5500, round, 0));
    let settle = out.settle.expect("settle detected");
    assert_eq!(settle.field, 1);
    assert_eq!(settle.delta(), 500);
    assert!(settle.conf >= 0.7);
    assert_eq!(schema.labels.balance, Some(1));
}

#[test]
fn unstable_field_is_not_a_settle() {
    let mut schema = Schema::default();
    let round = b"round-9";
    for i in 0..12 {
        schema.observe(&s2c(i * 10, if i % 2 == 0 { 1 } else { 2 }, round, 0));
    }
    let out = schema.observe(&s2c(200, 99, round, 0));
    assert!(
        out.settle.is_none(),
        "a field that always moves is not money"
    );
}

#[test]
fn field_types_refine() {
    let mut schema = Schema::default();
    let round = b"r";
    for i in 0..5 {
        schema.observe(&s2c(i, 1_700_000_000 + i, round, 0));
    }
    let stat = schema.stat(Dir::S2c, 1).unwrap();
    assert!(
        matches!(stat.ty, FieldType::Counter | FieldType::Card),
        "{:?}",
        stat.ty
    );
}

#[test]
fn luhn_accepts_a_known_card() {
    assert!(luhn("4242424242424242"));
    assert!(!luhn("4242424242424241"));
}
