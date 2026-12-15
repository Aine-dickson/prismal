//! What a host may set and read (HI-5.5, D-110, field report MS-005): the `ports` operation,
//! and `set_input` on a parameter that an intervention may change.

use prismal_host::Engine;
use serde_json::{json, Value as Json};

const PROGRAM: &str = "space Plane = euclidean(2)
model Climb in Plane {
  param { speed: Velocity = 2 m/s in [0 m/s, 10 m/s]; fixed: Length = 5 m }
  input { wind: Velocity = 0 }
  state { x: Length = 0 m }
  derived { reach: Length = x + fixed }
  flow { der(x) = speed + wind }
}
presentation Lab for Climb {
  view scene: spatial(Plane, scale: 1 m -> 10 px, y: up) { marker(origin + (x, 0 m)) as dot }
  panel controls { slider(speed, range: [0 m/s, 10 m/s]) }
  observe { reach_now = reach live }
}
";

fn call(e: &mut Engine, req: Json) -> Json {
    serde_json::from_str(&e.handle(&req.to_string())).unwrap()
}

fn ok(e: &mut Engine, req: Json) -> Json {
    let out = call(e, req.clone());
    out.get("ok").cloned().unwrap_or_else(|| panic!("{req}: {out}"))
}

#[test]
fn ports_list_what_a_host_may_set_and_read() {
    let mut e = Engine::new();
    let d = ok(&mut e, json!({ "protocol": 1, "op": "load", "text": PROGRAM }))["document"].as_str().unwrap().to_string();
    let i = ok(&mut e, json!({ "protocol": 1, "op": "open", "document": d, "presentation": "Lab" }))["instance"].as_str().unwrap().to_string();
    let p = ok(&mut e, json!({ "protocol": 1, "op": "ports", "instance": i }));

    let names = |k: &str| p[k].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(names("inputs"), ["wind"]);
    assert_eq!(names("parameters"), ["speed", "fixed"]);
    assert_eq!(names("outputs"), ["reach_now"]);
    // The parameter with a slider says how the panel offers it; the other has no control.
    assert_eq!(p["parameters"][0]["control"]["control"], "slider");
    assert_eq!(p["parameters"][0]["value"], 2.0);
    assert!(p["parameters"][0]["constraints"][0].as_str().unwrap().contains("speed"), "{p}");
    assert!(p["parameters"][1]["control"].is_null());
    assert_eq!(p["controls"][0]["set"], "set_control");
    assert_eq!(p["outputs"][0]["schedule"], "live");
    assert!(p["outputs"][0]["type"].is_object(), "{p}");
}

#[test]
fn a_host_sets_a_parameter_with_or_without_a_control() {
    let mut e = Engine::new();
    let d = ok(&mut e, json!({ "protocol": 1, "op": "load", "text": PROGRAM }))["document"].as_str().unwrap().to_string();
    let i = ok(&mut e, json!({ "protocol": 1, "op": "open", "document": d, "presentation": "Lab" }))["instance"].as_str().unwrap().to_string();
    let set = |e: &mut Engine, name: &str, v: f64| ok(e, json!({ "protocol": 1, "op": "set_input", "instance": i, "input": name, "value": v }));

    assert_eq!(set(&mut e, "speed", 4.0)["ok"], true);
    assert_eq!(set(&mut e, "fixed", 7.0)["ok"], true);
    let p = ok(&mut e, json!({ "protocol": 1, "op": "ports", "instance": i }));
    assert_eq!(p["parameters"][0]["value"], 4.0);
    assert_eq!(p["parameters"][1]["value"], 7.0);
    // The range of the parameter still holds.
    assert_eq!(set(&mut e, "speed", 50.0)["ok"], false);
    // A state binding is neither an input nor a parameter.
    let r = set(&mut e, "x", 1.0);
    assert_eq!(r["ok"], false);
    assert!(r["message"].as_str().unwrap().contains("not an input or a parameter"), "{r}");
}
