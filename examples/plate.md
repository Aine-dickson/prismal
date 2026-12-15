# Which way does heat flow?

A complete example: a hot spot on a metal plate, as a field of temperature on a grid, with arrows that show which way heat flows at a set of points, a lab where the learner adds heat by clicking and a narrated lesson. Every program on this page is compiled and its cases run by `cargo test` (`crates/prismal-web/tests/examples.rs`).

**Goal.** A learner sees a hot spot spread out, finds that heat always flows from hot to cold along the steepest slope, and that the arrows are longest where the temperature changes fastest and shrink as the plate evens out.
**How it is built.**

- *the plate*: a square grid of 40 by 40 cells, 20 cm on a side, and the temperature above the room's as a field on it, `T(p in plate)`; it starts with a hot spot in the middle;
- *the heat*: one flow, conduction (`alpha * laplacian(T)`); the edges say nothing, so they are insulated and no heat leaves the plate;
- *the slope*: two derived fields, the components of the downhill direction `-gradient(T)`, which `T(p in plate)` cannot hold as one vector (a field holds numbers, not vectors);
- *the arrows*: a collection of 81 probe points laid out in a 9 by 9 grid, and one arrow per probe, drawn from the probe along the slope read at that point;
- *the lab*: the temperature as a heatmap with the arrows over it, a click that adds heat where the learner points, and a slider for the arrows' size;
- *the lesson*: the spot spreading with its arrows, the arrows enlarged as the plate evens out, a second spot, and the learner's own.

## The model

```text
space Plane = euclidean(2)

model Plate in Plane {
  object Probe { param { spot: Point = origin } }
  grid plate(x: [0 m, 0.2 m], y: [0 m, 0.2 m], cells: (40, 40))
  param {
    alpha: Quantity<L^2/T> = 1e-4 m^2/s     // how fast heat spreads: the plate's thermal diffusivity
    gain:  Real            = 1               // how large the arrows are drawn
  }
  state {
    // A hot spot of 40 K above the room, 3 cm wide, in the middle.
    T(p in plate): Temperature = 40 K * exp(-(|p - (origin + (0.1 m, 0.1 m))| / 0.03 m)^2)
  }
  derived {
    // The downhill direction: heat flows from hot to cold, against the gradient. `gain` only
    // scales what the arrows show.
    downhill_x(p in plate): Quantity<Θ/L> = -gain * gradient(T).x
    downhill_y(p in plate): Quantity<Θ/L> = -gain * gradient(T).y
    peak: Temperature = T(origin + (0.1 m, 0.1 m))     // the middle, where the first spot is
    hottest: Temperature = max(T)
    average: Temperature = mean(T)
    beside: Quantity<Θ/L> = downhill_x(origin + (0.14 m, 0.1 m))     // 4 cm to the right of the spot, at gain 1
  }
  // 81 probe points, 2 cm apart, in a 9 by 9 grid.
  parts {
    probes: Probe[81] {
      spot = origin + ((mod(index - 1, 9) * 0.02 + 0.02) * 1 m, (floor((index - 1) / 9) * 0.02 + 0.02) * 1 m)
    }
  }
  flow der(T) = alpha * laplacian(T)
  event heat on request(c: Point) {
    set T(p) = T + 40 K * exp(-(|p - c| / 0.03 m)^2)
  }
}
```

- Temperatures are measured above the room's: `0 K` is the room's temperature.
- `T(p in plate)` makes `p` a point, so `|p - c|` is the distance from a cell to `c`, as in the ripple tank of chapter 16. The hot spot is the starting value; a click adds the same spot where it lands.
- `-gain * gradient(T).x` is the slope of `T` along `x`, with its sign reversed and scaled by `gain`, which is 1 unless the arrows are enlarged. The scaling is in the field because an arrow takes a tuple of slopes as it is, while a tuple times a number is a vector only where its dimension is declared (a vector with no declared dimension is a tuple, chapter 3). `gradient(T)` is a vector in a plane; `.x` and `.y` read its components. A field holds one number per cell, so the two components are two fields.
- A probe cannot read the plate's fields, which belong to the model, so its arrow is written in the view, where `downhill_x(b.spot)` reads the field at the probe's point.
- No heat leaves: the plate's edges are insulated, so `mean(T)` stays the same while the spot spreads.
- The spot is a Gaussian, so it stays one as it spreads: in two dimensions its peak falls as `a^2 / (a^2 + 4 alpha t)` and its width grows as `sqrt(a^2 + 4 alpha t)`, with `a = 3 cm`. The cases below check that.

## The lab

```text
presentation PlateLab for Plate {
  title "Which way does heat flow?"
  until t0 + 60 s
  view plate: spatial(Plane, scale: 1 m -> 2000 px, y: up) {
    heatmap(T, range: [0 K, 40 K])
    for b in probes {
      arrow((downhill_x(b.spot), downhill_y(b.spot)), from: b.spot, scale: 50 K/m -> 1 px, color: ink, label: none) as downhill
    }
    on click as c request heat(c)
  }
  panel controls {
    slider(gain, range: [1, 20], ends: ("small arrows", "large arrows"))
    button(restart, label: "Start again")
    text("Hottest point: {hottest:.1} above the room.")
  }
  layout row(plate, controls)
  observe {
    peak_5 = peak at t0 + 5 s
    average_5 = average at t0 + 5 s
    beside_5 = beside at t0 + 5 s
  }
}
```

- An arrow of a slope in K/m needs its own scale: `50 K/m -> 1 px` draws a slope of 50 K/m one pixel long. `gain` multiplies every arrow, so a plate that has nearly evened out can still be read.
- `on click as c request heat(c)` adds a hot spot where the learner clicks, whenever it runs.

```cases
run spreading of Plate with PlateLab {
  until t0 + 5 s
  expect {
    peak_5 == 12.41 K within 0.3 K          // 40 K a^2 / (a^2 + 4 alpha t), a = 3 cm, t = 5 s
    average_5 == 2.827 K within 0.02 K     // 40 K pi a^2 / (20 cm)^2: no heat leaves
    beside_5 == 197 K/m within 8 K/m        // 2 d T / s^2 at d = 4 cm, T = 12.41 K e^(-d^2/s^2), s^2 = a^2 + 4 alpha t
  }
}
```

The reference values come from the closed form of a Gaussian spreading by conduction in two dimensions. The grid's error is of the order of the cell width, 5 mm, against a spot 30 mm wide; the tolerances say how much the example accepts, not a fit.

## The lesson

```text
presentation PlateLesson for Plate {
  title "Which way does heat flow?"
  view plate: spatial(Plane, scale: 1 m -> 2000 px, y: up) {
    heatmap(T, range: [0 K, 40 K])
    for b in probes {
      arrow((downhill_x(b.spot), downhill_y(b.spot)), from: b.spot, scale: 50 K/m -> 1 px, color: ink, label: none) as downhill
    }
  }
  panel notes { text("Hottest point: {hottest:.1} above the room.") }
  layout row(plate, notes)
  permit learner { timeline_controls }

  timeline {
    scene spot {
      beat intro { narrate "A metal plate with a hot spot in the middle. The colours show the temperature. The arrows show which way heat flows." for 8.2 s }
      beat spread { run rate 2; narrate "Heat flows from hot to cold, along the steepest slope. The arrows point away from the spot, and they are longest on its sides, where the temperature changes fastest." for 11.7 s }
    }
    scene evening {
      beat flatten { intervene { set gain = 6 }; run rate 6; narrate "As the spot spreads, the slopes get gentler, so the arrows shrink. Here they are drawn six times larger. In the end the plate is one temperature and nothing flows." for 12 s }
    }
    scene again {
      beat two { intervene { set gain = 1 }; request heat(origin + (0.05 m, 0.15 m)); request heat(origin + (0.15 m, 0.05 m)); narrate "Two more spots. Each has its own arrows, and between them the arrows point towards the colder side." for 7.3 s }
      beat yours {
        explore limit 30 s {
          slider(gain, range: [1, 20], ends: ("small arrows", "large arrows"))
          button(heat(origin + (0.1 m, 0.15 m)), label: "Heat the top")
          button(restart, label: "Start again")
        } fallback {
          sequence { request heat(origin + (0.1 m, 0.15 m)); wait 3 s }
        }
      }
    }
  }
}
```

- `intervene { set gain = 8 }` changes the arrows' size without touching the heat. `run rate 6` plays six seconds of the plate per second of the lesson.
- `request heat(...)` adds a hot spot at a point, as a click does in the lab.
- The explore beat gives the learner the arrow size, a button that heats the top of the plate and a way to start again.

```cases
run lesson of Plate with PlateLesson {
  expect {
    end of intro == 8.2 s within 1e-9 s
  }
}
```

## Exporting the lesson

```sh
cargo run --release -p prismal-media -- examples/plate.md PlateLesson plate.mp4 --speech system
```

The narrations are timed for the system voice: the exporter reports any narration whose voice lasts longer than its `for`.
