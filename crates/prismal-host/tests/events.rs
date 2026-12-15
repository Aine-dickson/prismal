//! Model events as typed records for a host (HI-5.6, D-111, field report MS-002): the
//! `events` operation of an interactive session and of a lesson.

use prismal_host::Engine;
use serde_json::{json, Value as Json};

const PROGRAM: &str = "space Plane = euclidean(2)
model Ball in Plane {
  param { g: Acceleration = 9.81 m/s^2; h: Length = 10 m; m: Mass = 2 kg }
  state { pos: Point = origin + (0 m, h); vel: Vector<Velocity> = 0; hits: Real = 0 }
  discrete { airborne: Boolean = true }
  flow {
    der(pos) = if airborne then vel else 0
    der(vel) = if airborne then (0, -g) else 0
  }
  event landed on falling(pos.y) { set airborne = false; set vel = 0 }
  event nudge on request(j: Momentum) { set hits = hits + 1 }
}
presentation Lab for Ball {
  view scene: spatial(Plane, scale: 1 m -> 10 px, y: up) { marker(pos) as ball }
}
presentation Lesson for Ball {
  view scene: spatial(Plane, scale: 1 m -> 10 px, y: up) { marker(pos) as ball }
  timeline { scene s { beat fall { run rate 1 until landed } } }
}
";

fn ok(e: &mut Engine, req: Json) -> Json {
    let out: Json = serde_json::from_str(&e.handle(&req.to_string())).unwrap();
    out.get("ok").cloned().unwrap_or_else(|| panic!("{req}: {out}"))
}

#[test]
fn a_session_lists_its_events_ahead_of_the_instant_shown() {
    let mut e = Engine::new();
    let d = ok(&mut e, json!({ "protocol": 1, "op": "load", "text": PROGRAM }))["document"].as_str().unwrap().to_string();
    let i = ok(&mut e, json!({ "protocol": 1, "op": "open", "document": d, "presentation": "Lab" }))["instance"].as_str().unwrap().to_string();
    let fall = (2.0 * 10.0 / 9.81f64).sqrt();

    // Nothing was declared in the program: the host asks for the window it wants.
    let all = ok(&mut e, json!({ "protocol": 1, "op": "events", "instance": i }));
    assert_eq!(all["time"], 0.0);
    assert!(all["horizon"].as_f64().unwrap() >= 10.0, "{all}");
    assert_eq!(all["events"].as_array().unwrap().len(), 1, "{all}");
    let landed = &all["events"][0];
    assert_eq!(landed["name"], "landed");
    assert!((landed["t"].as_f64().unwrap() - fall).abs() < 1e-6, "{landed}");
    assert!(landed["payload"].is_null());

    // The next event after an instant, by name; none after the landing.
    let next = |e: &mut Engine, after: f64, event: &str| ok(e, json!({ "protocol": 1, "op": "events", "instance": i, "event": event, "after": after, "limit": 1 }));
    assert_eq!(next(&mut e, 0.5, "landed")["events"].as_array().unwrap().len(), 1);
    assert_eq!(next(&mut e, landed["t"].as_f64().unwrap(), "landed")["events"].as_array().unwrap().len(), 0);
    assert_eq!(next(&mut e, 0.0, "nudge")["events"].as_array().unwrap().len(), 0);

    // A requested event carries its payload as a typed value, in coherent SI units.
    ok(&mut e, json!({ "protocol": 1, "op": "seek", "instance": i, "time": 0.5 }));
    ok(&mut e, json!({ "protocol": 1, "op": "request", "instance": i, "event": "nudge", "payload": 3.0 }));
    let n = next(&mut e, 0.0, "nudge");
    assert_eq!(n["events"][0]["name"], "nudge");
    assert_eq!(n["events"][0]["payload"], 3.0, "{n}");
    assert_eq!(n["events"][0]["t"], 0.5);
    // `from` is inclusive, `after` is not; `to` bounds the window.
    let at = |e: &mut Engine, k: &str| ok(e, json!({ "protocol": 1, "op": "events", "instance": i, k: 0.5, "event": "nudge" }))["events"].as_array().unwrap().len();
    assert_eq!((at(&mut e, "from"), at(&mut e, "after")), (1, 0));
    assert_eq!(ok(&mut e, json!({ "protocol": 1, "op": "events", "instance": i, "to": 1.0 }))["events"].as_array().unwrap().len(), 1);
}

#[test]
fn a_lesson_lists_the_events_playback_reaches() {
    let mut e = Engine::new();
    let d = ok(&mut e, json!({ "protocol": 1, "op": "load", "text": PROGRAM }))["document"].as_str().unwrap().to_string();
    let i = ok(&mut e, json!({ "protocol": 1, "op": "open", "document": d, "presentation": "Lesson" }))["instance"].as_str().unwrap().to_string();
    let fall = (2.0 * 10.0 / 9.81f64).sqrt();
    let r = ok(&mut e, json!({ "protocol": 1, "op": "events", "instance": i, "event": "landed" }));
    let rec = &r["events"][0];
    assert_eq!(rec["name"], "landed");
    // Run at rate 1: the presentation instant and the model instant agree here.
    assert!((rec["at"].as_f64().unwrap() - fall).abs() < 1e-6, "{r}");
    assert!((rec["t"].as_f64().unwrap() - fall).abs() < 1e-6, "{r}");
    assert!(r["horizon"].as_f64().unwrap() >= fall);
    assert!(r["time"].is_null());
}
