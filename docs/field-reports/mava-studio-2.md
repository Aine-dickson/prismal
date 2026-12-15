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
- **Status:** done (D-111, 2026-12-15): the operation `events` answers typed records (name, instant, microstep, payload) for a window the host chooses, and the next occurrence after an instant (`after`, `limit` 1), for an interactive session and a lesson (HI-5.6). No notifications: the host asks.

## MS-003 A model input takes one number; a host cannot supply a dataset

- **Found:** 2026-11-05, same assessment and build.
- **Mava record:** L-012.
- **Limit:** `Instance::set_input(input, value: f64)` takes one number, typed by the input's declared type through `literal(value, &ty)`. `request` payloads accept a number, a vector, a point, an enumeration case or a member, as declared by the event (HI-4.3b). Neither takes a series or a table. Mava lessons collect data from learners (measurements in a table, a pooled class list) and need a model or a graph to use it (a graph of the learner's own table). The spec and tests read do not show a way to give a model a list of values at run time.
- **Reproduction:** none beyond reading `set_input` and `request` in `crates/prismal-host/src/instance.rs`.
- **Mava workaround:** none yet. Candidate: write the data into the program text or the IR as constants and replace the document with `update` (whole-document replacement, identities kept; fine-grained edits are on the backlog).
- **Suggested fix:** an input or payload type that carries a series (a list of numbers or pairs with units), or a document-level data table that a host can replace without a full program update. Whether the type system has a list or table type was not checked; if it does, the host operations need to accept it.
- **Status:** done for tables of rows (D-113, 2026-12-15): a table is a collection of row objects filled by `on request` events, and the operation `requests` sends the rows as one change (HI-4.3c). No list or table type; a series read as one value (an interpolated curve) is not covered.

## MS-004 The host's engine is not `Send`

- **Found:** 2026-12-09, building the Simulation node (F11). Prismal at `a97df9b` (`host-typed-observations`).
- **Mava record:** L-022.
- **Limit:** `Engine`, `Instance` and `Document` hold the compiled program in `Rc` (`Rc<Program>`, `Rc<CExpr>`, `Rc<RefCell<Option<(Config, Vec<f64>)>>>` inside `prismal_present::interact::Interactive`), so none of them is `Send`. HI-2.3 asks only that an engine is used from one thread at a time. A host framework that keeps its state behind a `Mutex` (Rux's native resources do) cannot hold an engine, although only one thread would ever use it: moving the value to another thread is refused at compile time.
- **Reproduction:** a struct holding `prismal_host::Engine` behind `std::sync::Mutex`, required to be `Send` (for example by `#[rux::resource]`); `cargo build` names the first `Rc` field that fails.
- **Mava workaround:** the engine is created on a dedicated thread owned by `mava-sim` and driven through a channel, so the handle the Studio keeps is `Send`.
- **Suggested fix:** `Arc` in place of `Rc` in the program and its compiled expressions, so an engine can be moved between threads (it still need not be `Sync`). If the cost on the web binding matters, the choice can be a type alias. Alternatively, state in HI-2.3 that an engine is confined to its creating thread, so a host plans for it.
- **Status:** done (D-112, 2026-12-15): `Arc` in place of `Rc`; `Engine`, `Instance` and `Document` are `Send` (not `Sync`), checked by a test.

## MS-005 A host sets a parameter only through a panel control, and the catalogue lists no ports

- **Found:** 2026-12-09, building ports and bindings (F12). Prismal at `a97df9b` (`host-typed-observations`).
- **Mava record:** L-025.
- **Limit:** Mava binds its own controls (a slider, a display) to a simulation and needs to set a model value and read another. `Instance::set_input` takes only a binding of role `input` (`prismal-present/src/interact.rs`: "`speed` is not an input of the model"), so a `param` such as the launch speed of the projectile lab cannot be set by a host. `set_control` can, but only for a control representation that a presentation panel declares for that binding (`slider(speed, ...)`), which the host finds by walking the frame's panel `reps` (`binding`, `id`, `min`, `max`, `value`). A program with a parameter and no panel control gives a host no way in. The catalogue (`catalogue` op) lists presentations, cases and model names only, so a host reads `Document::ir()` for `input` bindings and the frame for controls and has no typed list of what it may set or read; an observation's type and unit are known only after `observation_data` is read. Separately, changing a parameter at the instant shown does not restart state initialised from it (`vel = speed * (cos(angle), sin(angle))`), as the model's `relaunch` event does; that is the model's semantics, noted so a host knows a bound parameter and a launch are different things.
- **Reproduction:** `set_input("speed", 30.0)` on the projectile lab's `ThrowLab` presentation answers the refusal above; `set_control` on `ThrowLab.view.controls.slider.2` succeeds.
- **Mava workaround:** ports are the `input` bindings plus the numeric panel controls; parameters are set through `set_control`; outputs are the scalar `live` observations of the presentation.
- **Suggested fix:** a `ports` (or extended `catalogue`) operation answering, for a presentation, the settable inputs and parameters (name, type, unit, range, how it is set) and the readable observations with their types and units; and either `set_input` accepting an intervenable parameter (MK-6.10) with the same logging as a control, or a documented statement that hosts drive parameters through controls.
- **Status:** done (D-110, 2026-12-15): `set_input` accepts an intervenable parameter; the operation `ports` lists inputs, parameters, controls and outputs with types, units, values, constraints and how each is set (HI-5.5). A parameter that initialises state is still not restarted.

## MS-006 A diagnostic's byte offsets are in the extracted program, not in the Markdown document

- **Found:** 2026-12-10, building the source editor (F14). Prismal at `a97df9b` (`host-typed-observations`).
- **Mava record:** L-029.
- **Limit:** for a Markdown document the host checks `markdown_source(md)`, which keeps only the code blocks and blanks every other line so that line numbers match. `Diagnostic.span` (`line`, `col`, `start`, `end`) therefore has a line and column that are right for the document and byte offsets that are right only for the blanked text (a problem at byte 1196 of the document reports `start: 125`). `Document::locate` has the same offsets. An editor that holds the document's text and marks a problem in place cannot use the offsets.
- **Reproduction:** load the projectile example, change `speed: Velocity` to `speed: Velocityx`, read the span of `SX-E04` and index the document with it.
- **Mava workaround:** the editor places a mark from `line` and `col` and sizes it by `end - start`.
- **Suggested fix:** make `start` and `end` offsets into the text that was passed in (for Markdown, the document), or state in HI-6.1 which text they index and offer the document-relative pair as well.
- **Status:** done (D-109, 2026-12-15): `start` and `end` index the text passed in, for a Markdown document the document itself. `line` and `col` unchanged.
