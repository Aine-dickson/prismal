# Field report: Mava Studio 2

Mava Studio 2 (`github.com/Mava-labs/mava_studio_2`, private) is a course authoring studio written in Rust on Rux. It is a host of Prismal through the host interface (`docs/spec/05-host-interface.md`): lessons built in it embed Prismal models and views, run them on the host's clock, and drive items of its own from the model's values. Every limit it hits in Prismal is recorded here as it is found, and mirrored in Mava's own `docs/upstream-limits.md` under the entry named in each item.

Each entry says what Mava needed, what the host interface gives, how to reproduce it, what Mava does meanwhile, and the status here. These are requests for the owner's decision, not decisions: a change that is accepted becomes a D-### in the divergence register.

## MS-001 The host interface returns observations as text, not as values

- **Found:** 2026-11-05, while assessing the demands on Mava Studio (design work, no feature yet). Prismal at `69b1df2` (`docs-quality`).
- **Mava record:** L-010.
- **Limit:** `Instance::observations()` (`crates/prismal-host/src/instance.rs`, the `observations` operation of the protocol) builds each observation as formatted text lines with `fmt_data`. In a lesson only observations scheduled `on(...)` are listed, as lines such as `at 2 s: 3 m`. The typed result exists one level down: `prismal_present::data::Data` (`Value`, `Series`, `Events`) is returned by `Interactive::observe(name)`, but `Instance` keeps its mode in a private field, so a host that uses the host interface cannot reach it. Mava drives items of its own (a car on a road, a pointer on a number line) from a model's values and needs numbers with their units and instants, not text meant for a label. HI-5.4 says observations are available "as values and as text"; the interface offers the text.
- **Reproduction:** in `crates/prismal-host/tests/protocol.rs`, `environment_inputs_and_payloads` calls `observations` on the `Cart` lab; the answer for `log` is a list of strings (`obs["log"].to_string().contains("pushed at 1 s")`). Any observation answers the same way.
- **Mava workaround:** none yet. Candidates, neither adopted: parse the text (fragile: display units and rounding lose precision), or link `prismal-present` directly and run a session without the host interface (loses instance handling and the interpretation of input in HI-4.5).
- **Suggested fix:** an operation, or a structured form of `observations`, that answers the typed `Data`: a value with its type and unit, a series as `[instant, value]` pairs in coherent SI units, as `set_input` and `request` already take them. Keep the text form.
- **Status:** done (D-108, 2026-12-02): the operation `observation_data` answers typed values, series and event records, and a `live` observation is the value at the instant shown. Text form kept.

## MS-002 Model events reach the host only as text, with no subscription

- **Found:** 2026-11-05, same assessment and build.
- **Mava record:** L-011.
- **Limit:** a host learns that an event occurred only through a presentation observation declared in advance, `observe { log = event_log over [t0, t0 + 4 s] }`, whose answer is text lines such as `pushed at 1 s` (`crates/prismal-host/tests/protocol.rs`, `environment_inputs_and_payloads`). The typed record exists: `prismal_present::data::EventRec { event, name, t, n, zeno, payload }` and `Data::Events`. The host interface exposes none of it, offers no way to be told that an event occurred, and the window of the log must be declared in the program. Mava reacts to model events with scene changes (highlight the highest point, reveal a result when a ball lands) and, because runs are deterministic (PK-9.3), would schedule them ahead from the event's instant. Both need the event's name, instant and payload as data.
- **Reproduction:** as MS-001, with a model event and an `event_log` observation; `observations` answers strings.
- **Mava workaround:** none yet. Parsing the log text is the only route through the host interface.
- **Suggested fix:** typed event records through the host (name or identity, superdense instant, payload), for a window the host chooses, and an operation that answers "the instant at which event E first occurs after t" for a deterministic run, or a notification when a seek or run passes an event. Either serves; the first is enough for Mava.
- **Status:** open.

## MS-003 A model input takes one number; a host cannot supply a dataset

- **Found:** 2026-11-05, same assessment and build.
- **Mava record:** L-012.
- **Limit:** `Instance::set_input(input, value: f64)` takes one number, typed by the input's declared type through `literal(value, &ty)`. `request` payloads accept a number, a vector, a point, an enumeration case or a member, as declared by the event (HI-4.3b). Neither takes a series or a table. Mava lessons collect data from learners (measurements in a table, a pooled class list) and need a model or a graph to use it (a graph of the learner's own table). The spec and tests read do not show a way to give a model a list of values at run time.
- **Reproduction:** none beyond reading `set_input` and `request` in `crates/prismal-host/src/instance.rs`.
- **Mava workaround:** none yet. Candidate: write the data into the program text or the IR as constants and replace the document with `update` (whole-document replacement, identities kept; fine-grained edits are on the backlog).
- **Suggested fix:** an input or payload type that carries a series (a list of numbers or pairs with units), or a document-level data table that a host can replace without a full program update. Whether the type system has a list or table type was not checked; if it does, the host operations need to accept it.
- **Status:** open.
