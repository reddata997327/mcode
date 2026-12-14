use bytes::Bytes;
use mcode_stream::cbor;
use mcode_stream::envelope::{Envelope, EnvelopeError, Flags, MAGIC, Stream};
use mcode_stream::resume::{Attachment, Keyring, ResumeError, ResumeToken, Ttl, Watermark};

const KEY: &[u8] = b"table-key-32-bytes-long-ish-0123";

fn token(seq: u64, ts: u64) -> ResumeToken {
    ResumeToken {
        v: ResumeToken::V,
        eng: 0x1122_3344_5566_7788,
        src: 3,
        table: "settle".into(),
        cursor: vec![1, 2, 3, 4, 5, 6, 7, 8],
        seq,
        ts,
        kid: 1,
    }
}

fn keys() -> Keyring {
    let mut k = Keyring::new();
    k.insert(0, b"old-key".to_vec());
    k.insert(1, KEY.to_vec());
    k
}

#[test]
fn envelope_roundtrip_keeps_payload_and_cursor() {
    let env = Envelope {
        eng: 7,
        src: 9,
        table: "settle".into(),
        cursor: Bytes::from_static(b"\x01\x02\x03"),
        seq: 42,
        rows: 2,
        flags: Flags::default().with(Flags::FINAL, true),
        payload: Bytes::from_static(b"row0row1"),
    };
    let wire = env.encode(KEY);
    assert_eq!(&wire[..2], &MAGIC);
    let back = Envelope::decode(wire, KEY).expect("roundtrip");
    assert_eq!(back, env);
    assert!(back.flags.final_chunk());
    assert!(!back.flags.compressed());
}

#[test]
fn envelope_rejects_flipped_byte_and_foreign_key() {
    let env = Envelope {
        eng: 1,
        src: 1,
        table: "t".into(),
        cursor: Bytes::new(),
        seq: 1,
        rows: 1,
        flags: Flags::default(),
        payload: Bytes::from_static(b"x"),
    };
    let wire = env.encode(KEY);
    let mut bad = wire.to_vec();
    let last = bad.len() - 1;
    bad[last] ^= 0x01;
    assert_eq!(
        Envelope::decode(Bytes::from(bad), KEY),
        Err(EnvelopeError::Mac)
    );
    assert_eq!(
        Envelope::decode(wire, b"another key"),
        Err(EnvelopeError::Mac)
    );
}

#[test]
fn stream_numbers_chunks_and_carries_cursor() {
    let mut s = Stream::new(5, 1, "settle", KEY);
    let a = Envelope::decode(s.chunk(Bytes::from_static(b"a"), 1, false), KEY).unwrap();
    s.ack(Bytes::from_static(b"cur"));
    let b = Envelope::decode(s.chunk(Bytes::from_static(b"b"), 1, true), KEY).unwrap();
    assert_eq!((a.seq, a.cursor.len()), (0, 0));
    assert_eq!((b.seq, b.cursor.as_ref()), (1, b"cur".as_slice()));
    assert!(b.flags.final_chunk());
}

#[test]
fn resume_token_seals_and_opens() {
    let t = token(10, 1_000);
    let s = t.seal(KEY);
    assert!(!s.contains('='), "unpadded");
    let back = ResumeToken::open(&s, &keys(), 1_100, Ttl::default()).unwrap();
    assert_eq!(back, t);
}

#[test]
fn resume_token_rejects_tamper_wrong_kid_and_expiry() {
    // A valid payload under another key's tail: the mac must be the thing that fails.
    let valid = token(10, 1_000).seal(KEY);
    let other = token(10, 1_000).seal(b"another key");
    let head = &valid[..valid.len() - 22];
    let tail = &other[other.len() - 22..];
    let spliced = format!("{head}{tail}");
    assert!(matches!(
        ResumeToken::open(&spliced, &keys(), 1_100, Ttl::default()),
        Err(ResumeError::Mac)
    ));

    let unknown = ResumeToken {
        kid: 9,
        ..token(10, 1_000)
    }
    .seal(KEY);
    assert!(matches!(
        ResumeToken::open(&unknown, &keys(), 1_100, Ttl::default()),
        Err(ResumeError::KeyId(9))
    ));

    let old = token(10, 1_000).seal(KEY);
    assert!(matches!(
        ResumeToken::open(&old, &keys(), 1_000 + 24 * 3600 + 1, Ttl::default()),
        Err(ResumeError::Expired { .. })
    ));
}

#[test]
fn watermark_floor_and_replay_from() {
    let mut w = Watermark(100);
    assert!(w.admits(99, false), "watermark - 1 is still current");
    assert!(!w.admits(98, false));
    assert!(w.admits(98, true), "--replay-from bypasses the floor");
    w.advance(200);
    assert_eq!(w.0, 200);
}

#[test]
fn attachment_is_single_attach() {
    let mut attach = Attachment::default();
    let t = token(1, 5_000);
    let line = attach.issue(t).seal(KEY);
    assert_eq!(attach.live(), 1);
    attach
        .consume(&line, &keys(), 5_001, Ttl::default(), false)
        .unwrap();
    assert_eq!(attach.live(), 0);
    assert!(matches!(
        attach.consume(&line, &keys(), 5_002, Ttl::default(), false),
        Err(ResumeError::Reused)
    ));
}

#[test]
fn cbor_reader_skips_unknown_field() {
    let mut buf = Vec::new();
    cbor::put_map(&mut buf, 2);
    cbor::put_uint(&mut buf, 0);
    cbor::put_uint(&mut buf, 1);
    cbor::put_uint(&mut buf, 99);
    cbor::put_bstr(&mut buf, b"future");
    let mut r = cbor::Reader::new(&buf);
    assert_eq!(r.map_len().unwrap(), 2);
    assert_eq!(r.uint().unwrap(), 0);
    assert_eq!(r.uint().unwrap(), 1);
    assert_eq!(r.uint().unwrap(), 99);
    r.skip().unwrap();
    r.finish().unwrap();
}
