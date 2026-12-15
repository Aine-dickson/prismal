# How fast does the heart beat when you move?

A complete example: heart rate rising towards a level set by effort and falling back when the effort stops, with a lab where the learner moves one slider. It also counts the beats, so that a host drawing a heart can show one beat for every beat counted (see "Beside a picture of the heart"). Every program on this page is compiled and its cases run by `cargo test` (`crates/prismal-web/tests/examples.rs`).

**Goal.** A learner sees that the heart does not jump to a new rate when effort changes: it moves towards it, quickly at first, and that it comes back down more slowly than it went up. The learner reads the rate off a graph against time.
**How it is built.**

- *the target*: the rate the heart is heading for, resting rate plus effort times the room above it (`target`);
- *the approach*: one flow, the rate closing on its target with a time constant, shorter when rising than when falling;
- *the beats*: a second flow counts the beats, `der(beats) = rate`;
- *the lab*: the rate against time, one slider for effort, and a button to start again.

## The model

```text
model HeartRate {
  param {
    rest:      Frequency = 70 /min    // beats a minute lying still
    top:       Frequency = 190 /min   // the most the heart reaches: 220 less an age of 30 years
    effort:    Real      = 0          // 0 is lying still, 1 is flat out
    initial:   Frequency = 70 /min    // the rate when the run starts
    speed_up:  Time      = 30 s       // how long the rate takes to close on a higher target
    slow_down: Time      = 60 s       // and on a lower one
  }
  derived {
    target: Frequency = rest + effort * (top - rest)
  }
  state {
    rate:  Frequency = initial
    beats: Real      = 0
  }
  flow {
    der(rate)  = max(target - rate, 0 /min) / speed_up + min(target - rate, 0 /min) / slow_down
    der(beats) = rate
  }
}
```

- `effort` is a parameter, so the learner may change it at any instant and the model goes on from the heart rate it has reached.
- `der(rate)` is the gap to the target divided by a time constant: a rate that closes `1/e` of the gap every time constant. `max(gap, 0)` is the gap when the target is above the rate and zero otherwise, and `min(gap, 0)` the gap when it is below, so the time constant is `speed_up` going up and `slow_down` going down: recovery is slower than the rise. (A flow may not choose with `if` on a continuous value, so the choice is made with `max` and `min`.)
- `beats` is a count, so a whole run's beats are the area under the rate curve. It is part of the model so that a host can read it at any instant, and so that jumping back to an earlier instant gives the count of that instant.
- The numbers are chosen to show the shape, not measured: `top = 220 less age` is a rule of thumb for an age of 30 years, and the two time constants are of the order of a minute. Check them against a source before a lesson relies on them.

## The lab

```text
presentation HeartRateLab for HeartRate {
  title "How fast does the heart beat when you move?"
  until t0 + 300 s
  view over_time: plot(x: [0 s, 300 s], y: [40 /min, 200 /min]) {
    title("Heart rate")
    series_plot(rate every 1 s, color: red)
  }
  panel controls {
    slider(effort, range: [0, 1], ends: ("lying still", "flat out"))
    button(restart, label: "Start again")
    text("Heart rate: {rate:.0}. Beats so far: {beats:.0}.")
  }
  layout row(over_time, controls)
  observe {
    rate_now  = rate live
    beats_now = beats live
    rate_end  = rate at t0 + 300 s
    beats_end = beats at t0 + 300 s
    rate_2min = rate at t0 + 120 s
  }
}
```

- The two `live` observations, `rate_now` and `beats_now`, are the values at the instant shown. A host reads them with the `observation_data` operation of the host interface, as numbers.

```cases
run still of HeartRate with HeartRateLab {
  until t0 + 300 s
  expect {
    rate_end == 70 /min within 0.001 /min
    beats_end == 350 within 0.001       // 70 beats a minute for 5 minutes
  }
}

run jogging of HeartRate with HeartRateLab {
  param { effort = 0.5 }
  config { rtol = 1e-8 }
  until t0 + 300 s
  expect {
    rate_end == 130 /min within 0.01 /min        // 70 + 0.5 x (190 - 70), after ten time constants
    beats_end == 620.0 within 0.01               // 130/60 x 300 less 1 beat/s x 30 s x (1 - e^-10)
  }
}

run recovering of HeartRate with HeartRateLab {
  param { initial = 190 /min }
  config { rtol = 1e-8 }
  until t0 + 300 s
  expect {
    rate_2min == 86.24 /min within 0.01 /min     // 70 + 120 e^-2, two slow time constants after flat out
  }
}
```

The reference values are the closed forms of a rate closing on a fixed target: `r(t) = target + (initial - target) e^(-t/tau)` and, integrating, `beats(t) = target t + (initial - target) tau (1 - e^(-t/tau))` with the rates in beats a second. The third run starts at the top rate with no effort, and falls with the slow time constant.

## Beside a picture of the heart

A host that draws a heart (a learning platform showing a structure beside this lab) needs only two numbers from this model: the rate, for a label, and the count of beats. A host that plays one drawn beat for each counted beat shows the heart beating at the model's rate with nothing else passed between them, and because the model is deterministic, scrubbing the lab back to an earlier instant gives the beat count of that instant, so the picture follows. With the host interface, each frame:

1. `seek` the instance to the instant to show;
2. `observation_data` answers `{ "time": t, "observations": { "beats_now": { "kind": "value", "value": 12.4, ... }, ... } }`;
3. the host sets its picture to `beats_now` beats, in whatever way it draws one.
