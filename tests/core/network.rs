use souls::network::{PendingMsg, WireKind, WireMessage, pending};
use std::time::Instant;

#[test]
fn wire_msg_roundtrip() {
    let w = WireMessage {
        id: 42,
        ts_ms: 123,
        kind: WireKind::Msg("hi".into()),
    };
    let b = bitcode::encode(&w);
    let d: WireMessage = bitcode::decode(&b).unwrap();
    assert_eq!(d.id, 42);
    match d.kind {
        WireKind::Msg(body) => assert_eq!(body, "hi"),
        _ => panic!("wrong variant"),
    }
}

#[test]
fn wire_ack_roundtrip() {
    let w = WireMessage {
        id: 7,
        ts_ms: 1,
        kind: WireKind::Ack(42),
    };
    let b = bitcode::encode(&w);
    let d: WireMessage = bitcode::decode(&b).unwrap();
    match d.kind {
        WireKind::Ack(id) => assert_eq!(id, 42),
        _ => panic!("wrong variant"),
    }
}

#[test]
fn pending_ack_removes_message() {
    let id = 999_002u64;
    pending().lock().unwrap().insert(
        id,
        PendingMsg {
            to: "peer".into(),
            payload: vec![1, 2, 3],
            attempts: 1,
            last_sent: Instant::now(),
        },
    );
    assert!(pending().lock().unwrap().contains_key(&id));
    pending().lock().unwrap().remove(&id);
    assert!(!pending().lock().unwrap().contains_key(&id));
}
