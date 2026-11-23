//! RPC contract tests: JSON shapes, session isolation, malformed input.
//! These pin the exact protocol the web worker and UI consume.
use jungle_bridge::rpc::{dispatch, parse_json, render, Sessions};

fn call(s: &mut Sessions, req: &str) -> String {
    dispatch(s, req)
}

fn field(resp: &str, key: &str) -> String {
    let v = parse_json(resp).expect("response must be valid JSON");
    render(v.get(key).expect("field present"))
}

#[test]
fn full_session_script() {
    let mut s = Sessions::new();
    let h: i64 = {
        let r = call(&mut s, r#"{"h":0,"m":"create","p":{}}"#);
        field(&r, "h").parse().expect("handle")
    };
    let req = |m: &str, p: &str| format!(r#"{{"h":{h},"m":"{m}","p":{p}}}"#);

    let r = call(&mut s, &req("setDifficulty", r#"{"difficulty":"medium"}"#));
    assert!(r.contains(r#""ok":true"#), "{r}");

    let r = call(&mut s, &req("newGame", r#"{"first":"TOP"}"#));
    assert!(r.contains(r#""side":"TOP""#), "{r}");
    assert!(r.contains(r#""terminal":false"#), "{r}");

    let r = call(&mut s, &req("legalMoves", "{}"));
    assert_eq!(r.matches("\"fr\"").count(), 24, "{r}");

    let r = call(&mut s, &req("movesFor", r#"{"r":2,"c":0}"#));
    assert_eq!(r.matches("\"fr\"").count(), 3, "{r}");
    assert!(r.contains(r#""fc":0,"tr":3,"tc":0"#), "{r}");

    let r = call(
        &mut s,
        &req("humanMove", r#"{"fr":2,"fc":0,"tr":3,"tc":0}"#),
    );
    assert!(r.contains(r#""ok":true"#), "{r}");
    assert!(r.contains(r#""side":"BOTTOM""#), "{r}");
    assert!(r.contains(r#""fc":0,"tr":3,"tc":0"#), "{r}");

    let r = call(&mut s, &req("aiMove", r#"{"maxDepth":2,"timeMs":0}"#));
    assert!(r.contains(r#""ok":true"#), "{r}");
    assert!(r.contains(r#""side":"TOP""#), "{r}");

    let r = call(&mut s, &req("status", "{}"));
    assert!(r.contains(r#""plies":2"#), "{r}");
    assert!(r.contains(r#""resultReason":"""#), "{r}");

    let r = call(&mut s, &req("snapshot", "{}"));
    assert!(r.contains(r#""board":""#), "{r}");

    let r = call(&mut s, &req("undo", "{}"));
    assert!(r.contains(r#""ok":true"#), "{r}");
    let r = call(&mut s, &req("status", "{}"));
    assert!(r.contains(r#""plies":1"#), "{r}");

    // Rejects keep their shape.
    let r = call(
        &mut s,
        &req("humanMove", r#"{"fr":3,"fc":3,"tr":3,"tc":4}"#),
    );
    assert!(r.contains(r#""ok":false"#) && r.contains("empty"), "{r}");
    // After undo it is BOTTOM's turn, so moving the TOP rat is wrong-side.
    let r = call(
        &mut s,
        &req("humanMove", r#"{"fr":3,"fc":0,"tr":4,"tc":0}"#),
    );
    assert!(r.contains(r#""ok":false"#) && r.contains("wrong-side"), "{r}");
}

#[test]
fn ai_move_deadline_epoch_is_forwarded_safely() {
    use jungle_engine::search::clock_ms;
    let mut s = Sessions::new();
    call(&mut s, r#"{"h":0,"m":"create","p":{}}"#);
    call(
        &mut s,
        r#"{"h":0,"m":"setDifficulty","p":{"difficulty":"hard"}}"#,
    );
    call(&mut s, r#"{"h":0,"m":"newGame","p":{"first":"TOP"}}"#);
    let deadline = clock_ms() + 200;
    let r = call(
        &mut s,
        &format!(r#"{{"h":0,"m":"aiMove","p":{{"deadlineEpochMs":{deadline}}}}}"#),
    );
    assert!(r.contains(r#""ok":true"#), "{r}");
    assert!(r.contains(r#""plies":1"#), "{r}");

    // An expired deadline still applies a legal fallback instead of trapping.
    let r = call(
        &mut s,
        r#"{"h":0,"m":"aiMove","p":{"deadlineEpochMs":1}}"#,
    );
    assert!(r.contains(r#""ok":true"#), "{r}");
    assert!(r.contains(r#""plies":2"#), "{r}");
}

#[test]
fn sessions_are_isolated() {
    let mut s = Sessions::new();
    call(&mut s, r#"{"h":0,"m":"create","p":{}}"#);
    call(&mut s, r#"{"h":0,"m":"create","p":{}}"#);
    call(
        &mut s,
        &req2(0, "newGame", r#"{"first":"TOP"}"#),
    );
    call(
        &mut s,
        &req2(1, "newGame", r#"{"first":"BOTTOM"}"#),
    );
    let r0 = call(&mut s, &req2(0, "status", "{}"));
    let r1 = call(&mut s, &req2(1, "status", "{}"));
    assert!(r0.contains(r#""side":"TOP""#));
    assert!(r1.contains(r#""side":"BOTTOM""#));
    // Move in session 0 only.
    call(
        &mut s,
        &req2(0, "humanMove", r#"{"fr":2,"fc":0,"tr":3,"tc":0}"#),
    );
    let r1 = call(&mut s, &req2(1, "status", "{}"));
    assert!(r1.contains(r#""plies":0"#));
}

fn req2(h: i64, m: &str, p: &str) -> String {
    format!(r#"{{"h":{h},"m":"{m}","p":{p}}}"#)
}

#[test]
fn malformed_input_never_traps() {
    let mut s = Sessions::new();
    for bad in [
        "",
        "{",
        "null",
        "[]",
        r#"{"m":"nope","p":{}}"#,
        r#"{"h":99,"m":"status","p":{}}"#,
        r#"{"h":0,"m":"humanMove","p":{"fr":"x"}}"#,
        r#"{"h":0,"m":"setDifficulty","p":{"difficulty":"extreme"}}"#,
        "{\"h\":0,\"m\":\"newGame\",\"p\":{\"first\":\"\\ud800\"}}",
    ] {
        let r = call(&mut s, bad);
        assert!(
            r.contains(r#""ok":false"#),
            "input {bad:?} gave {r}"
        );
        // Response must itself be valid JSON.
        assert!(parse_json(&r).is_some());
    }
}

#[test]
fn json_round_trip() {
    for good in [
        r#"{"a":[1,-2,true,null,"x\"y"],"b":{}}"#,
        r#"{"h":3,"m":"aiMove","p":{"maxDepth":4,"timeMs":1600}}"#,
    ] {
        let v = parse_json(good).expect("parse");
        let back = render(&v);
        assert_eq!(parse_json(&back).expect("reparse"), v);
    }
}
