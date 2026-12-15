//! A host supplies a dataset as rows (HI-4.3c, D-113, field report MS-003): a collection of
//! row objects filled by requests, sent together by the `requests` operation.

use prismal_host::Engine;
use serde_json::{json, Value as Json};

const PROGRAM: &str = "space Plane = euclidean(2)
model Table in Plane {
  object Row { state { x: Length = 0 m; y: Length = 0 m } }
  parts { rows: Row[max inf] }
  event add on request(px: Length, py: Length) { create rows { x = px; y = py } }
  event clear on request { }
  for r in rows { event gone on clear { destroy r } }
  derived { n: Real = count(rows); mean_y: Length = sum(r.y for r in rows) / count(rows) otherwise 0 m }
}
presentation Lab for Table {
  view scene: spatial(Plane, scale: 1 m -> 10 px, y: up) { for r in rows { marker(origin + (r.x, r.y)) as pt } }
  panel numbers {
    label(n)
    label(mean_y)
  }
}
";

fn call(e: &mut Engine, req: Json) -> Json {
    serde_json::from_str(&e.handle(&req.to_string())).unwrap()
}

fn setup() -> (Engine, String) {
    let mut e = Engine::new();
    let d = call(&mut e, json!({ "protocol": 1, "op": "load", "text": PROGRAM }));
    assert!(d["ok"]["document"].is_string(), "{d}");
    let d = d["ok"]["document"].as_str().unwrap().to_string();
    let i = call(&mut e, json!({ "protocol": 1, "op": "open", "document": d, "presentation": "Lab" }));
    let i = i["ok"]["instance"].as_str().unwrap_or_else(|| panic!("{i}")).to_string();
    (e, i)
}

fn labels(e: &mut Engine, i: &str) -> Vec<String> {
    let f = call(e, json!({ "protocol": 1, "op": "frame", "instance": i, "time": 0.0 }));
    fn walk(v: &Json, out: &mut Vec<String>) {
        match v {
            Json::Object(m) => {
                if let Some(t) = m.get("text").and_then(Json::as_str) {
                    out.push(t.to_string());
                }
                m.values().for_each(|c| walk(c, out));
            }
            Json::Array(a) => a.iter().for_each(|c| walk(c, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    walk(&f, &mut out);
    out
}

fn rows(pairs: &[(f64, f64)]) -> Vec<Json> {
    pairs.iter().map(|(x, y)| json!({ "event": "add", "payload": [x, y] })).collect()
}

#[test]
fn a_batch_of_rows_is_one_change_and_can_be_replaced() {
    let (mut e, i) = setup();
    let r = call(&mut e, json!({ "protocol": 1, "op": "requests", "instance": i, "requests": rows(&[(1.0, 2.0), (2.0, 4.0), (3.0, 9.0)]) }));
    assert_eq!(r["ok"]["applied"], 3, "{r}");
    let t = labels(&mut e, &i).join("|");
    assert!(t.contains("n = 3|mean_y = 5 m"), "{t}");

    // Replace: clear the members, then add the new rows, in one batch.
    let mut batch = vec![json!({ "event": "clear" })];
    batch.extend(rows(&[(10.0, 20.0)]));
    let r = call(&mut e, json!({ "protocol": 1, "op": "requests", "instance": i, "requests": batch }));
    assert_eq!(r["ok"]["applied"], 2, "{r}");
    let t = labels(&mut e, &i).join("|");
    assert!(t.contains("n = 1|mean_y = 20 m"), "{t}");

    // A refused request leaves none of the batch applied.
    let bad = vec![rows(&[(5.0, 5.0)])[0].clone(), json!({ "event": "add", "payload": [1.0] })];
    let r = call(&mut e, json!({ "protocol": 1, "op": "requests", "instance": i, "requests": bad }));
    assert_eq!(r["ok"]["ok"], false, "{r}");
    assert_eq!(r["ok"]["index"], 1, "{r}");
    assert_eq!(labels(&mut e, &i).join("|"), t);
}
