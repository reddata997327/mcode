use bytes::Bytes;
use mcode_casino::frame::{Capture, Dir, Frame, Handshake, Opcode};
use mcode_casino::lane::forge::build;
use mcode_casino::lane::inject::{Layer, Model, ORDER, patch};
use mcode_casino::lane::mem::{Ty, chains, narrow, scan, write_at};
use mcode_casino::lane::replay::{Idempotency, backoff_ms, jitter_ms};
use mcode_casino::lane::rng::{Lcg, Mt, solve_lcg};
use mcode_casino::proto::wire::{self, write_varint};
use mcode_casino::sign::{self, SignKind, SignPlan};

fn pb_varint(id: u32, v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    write_varint(&mut out, u64::from(id) << 3);
    write_varint(&mut out, v);
    out
}

#[test]
fn forge_edits_in_place_and_resigns() {
    let body = pb_varint(1, 5000);
    let plan = SignPlan {
        kind: SignKind::HmacSha256,
        off: body.len(),
        len: 32,
        mac_range: 0..body.len(),
        key: Some(b"table-key".to_vec()),
    };
    let mut template = body.clone();
    assert!(sign::apply(&plan, &mut template), "template is signed");

    let forged = build(&template, 1, 75_000, &plan).expect("forge builds");
    assert_ne!(forged.as_ref(), template.as_slice());
    let parsed = wire::parse(&forged[..forged.len() - 32]).expect("body parses");
    assert_eq!(parsed[0].varint, Some(75_000));
    assert!(plan.verify(&forged[..forged.len() - 32], &forged[forged.len() - 32..]));
}

#[test]
fn sign_probe_sees_a_static_tag_and_an_hmac() {
    let handshake = Handshake::default();

    let body = pb_varint(1, 1000);
    let tag = [0xAB; 32];
    let mut payload = body.clone();
    payload.extend_from_slice(&tag);
    let capture = Capture {
        handshake: handshake.clone(),
        frames: vec![
            Frame::new(Dir::C2s, 1, Opcode::Binary, Bytes::from(payload.clone()), 0),
            Frame::new(Dir::C2s, 2, Opcode::Binary, Bytes::from(payload), 0),
        ],
    };
    let finding = sign::probe(&capture);
    assert_eq!(finding.plan.kind, SignKind::StaticTag);
    assert_eq!(finding.plan.off, body.len());
    assert_eq!(finding.plan.key.as_deref(), Some(&tag[..]));

    let mut p1 = body.clone();
    p1.extend_from_slice(&[1u8; 32]);
    let mut p2 = body.clone();
    p2.extend_from_slice(&[2u8; 32]);
    let capture = Capture {
        handshake,
        frames: vec![
            Frame::new(Dir::C2s, 1, Opcode::Binary, Bytes::from(p1), 0),
            Frame::new(Dir::C2s, 2, Opcode::Binary, Bytes::from(p2), 0),
        ],
    };
    let finding = sign::probe(&capture);
    assert_eq!(finding.plan.kind, SignKind::HmacSha256);
    assert_eq!(finding.plan.len, 32);
}

#[test]
fn inject_layers_apply_in_order() {
    let bundle = b"var state={balance:1000};var balance=1000;";
    let model = Model {
        literal: "1000".into(),
        target: 15_000,
        property: "balance".into(),
        state: "__state".into(),
        frame_field: "balance".into(),
    };
    assert_eq!(ORDER[0], Layer::FrameHook);

    let constant = patch(bundle, Layer::Constant, &model).unwrap();
    let text = core::str::from_utf8(&constant.bytes).unwrap();
    assert_eq!(text.matches("15000").count(), 2);

    let hook = patch(bundle, Layer::FrameHook, &model).unwrap();
    let js = core::str::from_utf8(&hook.bytes).unwrap();
    assert!(js.contains("WebSocket.prototype.send"));
    assert!(js.contains("settle"));

    let proxy = patch(bundle, Layer::Proxy, &model).unwrap();
    assert!(
        core::str::from_utf8(&proxy.bytes)
            .unwrap()
            .contains("new Proxy")
    );
}

#[test]
fn mem_scans_narrows_and_writes() {
    let mut buf = vec![0u8; 64];
    buf[8..12].copy_from_slice(&5000i32.to_le_bytes());
    buf[40..44].copy_from_slice(&5000i32.to_le_bytes());
    buf[44..48].copy_from_slice(&5000i32.to_le_bytes());
    let hits = scan(&buf, 5000, Ty::I32);
    assert_eq!(hits, vec![8, 40, 44]);
    let ch = chains(&buf, 5000);
    assert!(ch.contains(&(40, 4)), "{ch:?}");

    assert!(write_at(&mut buf, 8, 3000, Ty::I32));
    let left = narrow(&buf, &hits, 3000, Ty::I32);
    assert_eq!(left, vec![8]);
    assert_eq!(scan(&buf, 5000, Ty::I32), vec![40, 44]);
}

#[test]
fn replay_jitter_is_bounded_and_backoff_grows() {
    let j = jitter_ms(200, 7);
    assert!(j.iter().all(|ms| (5..=40).contains(ms)));
    assert!(j.windows(2).any(|w| w[0] != w[1]), "jitter spreads");
    assert!(backoff_ms(3) > backoff_ms(0));
    assert_eq!(Idempotency::Fanout, Idempotency::Fanout);
}

fn lcg_sequence(n: usize) -> (Lcg, Vec<u64>) {
    let mut me = Lcg {
        a: 1_103_515_245,
        c: 12_345,
        m: 1 << 31,
        x: 42,
    };
    let xs = (0..n).map(|_| me.advance()).collect();
    (me, xs)
}

#[test]
fn lcg_is_recovered_from_outputs_alone() {
    let (truth, xs) = lcg_sequence(8);
    let solved = solve_lcg(&xs).expect("lcg solved");
    assert_eq!(solved.a, truth.a);
    assert_eq!(solved.c, truth.c);
    assert_eq!(solved.m, truth.m);
    assert_eq!(solved.peek(5), truth.peek(5));
}

#[test]
fn mt19937_state_is_recovered_from_624_outputs() {
    let mut truth = Mt::new(5489);
    let outs: Vec<u32> = (0..624).map(|_| truth.next_u32()).collect();
    let mut recovered = Mt::from_outputs(&outs).expect("state recovered");
    for _ in 0..10 {
        assert_eq!(recovered.next_u32(), truth.next_u32());
    }
}

#[test]
fn mt19937_matches_the_reference_first_output() {
    let mut mt = Mt::new(5489);
    assert_eq!(mt.next_u32(), 3_499_211_612);
}

#[test]
fn forged_frame_keeps_untouched_field_bytes() {
    // Field 3 is a length-delimited blob that must survive verbatim when field 1 changes width.
    let mut body = pb_varint(1, 1);
    write_varint(&mut body, (3 << 3) | 2);
    write_varint(&mut body, 3);
    body.extend_from_slice(b"xyz");
    let plan = SignPlan {
        kind: SignKind::HmacTruncated(16),
        off: body.len(),
        len: 16,
        mac_range: 0..body.len(),
        key: Some(b"k".to_vec()),
    };
    let mut template = body.clone();
    sign::apply(&plan, &mut template);
    let forged = build(&template, 1, 200_000, &plan).unwrap();
    let stripped = &forged[..forged.len() - 16];
    let fields = wire::parse(stripped).unwrap();
    assert_eq!(fields[0].varint, Some(200_000));
    assert_eq!(&stripped[fields[1].value.clone()], b"xyz");
}
