# Changelog

All notable changes to Mingot will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.8.0] - Unreleased

### Added

- **Serde round-trip property tests** (`tests/serde_roundtrip_props.rs`,
  256 cases per property): randomized `NodeGraph` JSON round-trips preserve
  node ids, definitions, and connection sets with byte-identical
  re-serialization; schema-version validation rejects wrong/missing versions;
  `DesignTokens` JSON round-trips preserve tokens and full `Theme`
  reconstruction. Enforced in CI via `cargo test --all-features`
  (`proptest = "1"` dev-dependency).

### Documentation

- **0.8.0 documentation pass**:
  - `README.md`: added Precision Node Graphs section (7A/7B/7C, pure kernel,
    precision lattice, refuse-to-fire numerics, runnable-style example),
    Echo-Back Component API section with code example, `node-graph` feature
    in Installation, updated version pins to `0.8`, Phase 1–7 roadmap summary,
    and fixed the stale `Theme { .. }` snippet (now `ThemeBuilder`).
  - `src/lib.rs`: crate docs now list the `node-graph` feature, document the
    echo-back convention and refuse-to-fire node-graph numerics, and include
    compiling doctests for both (no longer `rust,ignore` for these). Bounded-
    precision wording aligned (28–29 significant digits, 96-bit mantissa).
  - `COMPONENT_GUIDELINES.md`: added the Echo-Back Convention section and
    replaced the old `RwSignal` two-way-binding recommendation with the
    `ReadSignal` + `on_change` + `echo_signal` pattern (bare-`ReadSignal` and
    closure-`Callback` rules, loop-guard and context rules, migration example).
  - `ROADMAP.md`: Phase 7 (7A–7C) marked complete; verified precision-quality
    checkboxes ticked; serde property-test gate ticked; `≥90%` native coverage
    gate left open with measured `cargo-tarpaulin` baselines recorded.
  - `Cargo.toml` `description` (crates.io summary): bounded-precision wording
    ("28-29 digit decimals, and refuse-to-fire numerics") replacing "arbitrary-
    precision decimals".

### Removed

- Removed unused, never-reexported `leptos_meta` and `leptos_router` from the
  library's `[dependencies]` (neither is used anywhere in `src/`; `demo` already
  declares its own copies). Eliminates dead transitive build weight and future
  dependabot churn on those two packages. Also un-yanked `pin-project-lite`
  in `Cargo.lock` (0.2.19).

#### CONTEXT.md decommissioned (docs)

- Deleted `docs/CONTEXT.md` — a pre-memory-era state snapshot that rotted by
  construction (test counts, versions, phase status drifting from reality).
  Its durable content was salvaged:
  - `docs/DECISIONS.md` — new thin decision records (D1–D9, pointer-style:
    rust_decimal-not-Amari pivot, text-input doctrine, Callback/Cow props,
  theme system, zero-cost features, node-graph doctrine, bounded-precision
  honesty, per-domain error homes).
  - `AGENTS.md` — new pointer file for AI agents: where truth lives
    (CHANGELOG/ROADMAP/DECISIONS/plans/audits/lib.rs/Cargo.toml), working
    conventions, and an explicit no-state-snapshots policy.
  Living working state belongs to the IA memory service, not the repo.

### Changed

#### Audit remediation (breaking)

- **Breaking**: `Fraction::new` and `Fraction::from_mixed` now return
  `Result<Self, FractionError>` — a zero denominator is a
  `ZeroDenominator` error instead of a constructor panic, for
  programmatic callers. (The UI parse path already rejected zero
  denominators as invalid input; demo behavior is unchanged.) Known
  remaining panic surface, tracked for a follow-up:
  `from_mixed` multiplication overflow at the `i64` extremes
- **Breaking**: `formula_input::evaluate` returns
  `Result<f64, FormulaParseError>` (variants `UnknownOperator`,
  `UnknownUnaryOperator`, `FunctionArity`, `UndefinedVariable`); messages
  unchanged
- **Breaking**: `parse_interval`/`parse_bound` return
  `Result<_, IntervalError>` (`BracketMismatch`, `InvalidFormat`,
  `InvalidBound`); no public `Result<_, String>` APIs remain
- `validate()` now reports `IssueKind::DuplicateProducer` for positional
  inputs driven by multiple connections (static arm of the engine's
  build-time refusal)
- README: all five stale "Amari integration" references rewritten to the
  rust_decimal reality; ecosystem link corrected
- lib.rs documents the per-domain error-home convention

#### Echo-back component API convention (breaking)

- **Breaking**: Boolean-toggle components (`Switch`, `Checkbox`, `Radio`,
  `Popover`, `AccordionItem`, `Banner`) now take optional `ReadSignal` value
  props instead of `RwSignal` — read-signals in, intent-callbacks out; the
  parent owns state. `Popover` and `AccordionItem` gain `on_change:
  Option<Callback<bool>>`. Controlled usage changes from
  `checked=signal(...)` to `checked=read` (the `ReadSignal` half of `signal(..)`;
  `Some(read)` is not accepted by the prop macro) + `on_change=Callback::new(move |v| set.set(v))`.
  Uncontrolled usage is unchanged. See docs/plans/2026-10-09-echo-back.md.

- **Breaking**: Text and index components (`Select`, `Textarea`,
  `FormulaInput`, `NumberInput`, `RadioGroup`, `Tabs`, `Table`,
  `TableWithPagination`) take optional `ReadSignal` value props instead of
  `RwSignal` (read-signals in, intent-callbacks out). `Tabs.active` and
  `TableWithPagination.current_page` become optional and gain callbacks
  (`on_change`, `on_page_change`); sort props on both table variants are
  read-only. `RadioGroup`'s underscored `_value`/`_on_change`
  placeholders are promoted to real `value`/`on_change` props with
  group-managed context state (no coordinated children yet); the unused
  `_name` placeholder is **deleted** — there is no `name` prop. Controlled
  usage:
  `value=read` (bare `ReadSignal`; `Some(..)` is rejected by the prop macro) +
  `on_change=Callback::new(move |v| set.set(v))`.

- **Breaking**: Structured scientific inputs (`AngleInput`, `IntervalInput`,
  `VectorInput`, `CoordinateInput`, `TensorInput`, `MatrixInput`,
  `PointLocator`, `UnitInput`, `FractionInput`, `EquationEditor`) take
  optional `ReadSignal` value props instead of `RwSignal`; external value
  changes now sync inward automatically via the shared `echo_signal` helper.
  Commit callbacks (`on_change` family) unchanged.

#### Relicensing to Apache-2.0 + CLA

- **License**: `AGPL-3.0-only` → `Apache-2.0` (per the IA ecosystem standard)
  - `Cargo.toml` `license` field updated
  - `LICENSE-AGPL` and `LICENSE-MIT` removed; `LICENSE-APACHE` retained
  - All 125 source file SPDX headers changed `AGPL-3.0-only` → `Apache-2.0`
  - `README.md` License section rewritten; `CONTRIBUTING.md` added
    referencing the [Industrial Algebra CLA](https://github.com/Industrial-Algebra/.github/blob/main/CLA.md)
  - Published versions v0.7.0 and earlier (`MIT OR Apache-2.0`) are unaffected;
    no AGPL version was ever published

### Added

#### Node Graph Editor (Phase 7A + 7B) — `node-graph` feature

- Precision-aware graph data model (typed ports, precision-flow verdicts,
  cycle detection, whole-graph validation, versioned JSON serialization)
- SVG visual editor components (NodeCanvas / Node / NodePort / NodeConnection)
- Interactive canvas: background-drag pan, wheel zoom about the cursor,
  drag-from-output → drop-on-input connections (port hit-testing)
- Keyboard accessibility: `Delete` removes selected nodes, arrow keys nudge
  (`Shift` for fine steps); canvas is focusable (`tabindex`, `role`)
- Model: `remove_node` (drops the node and every connection touching it) and
  `disconnect` (keeps derived adjacency consistent across parallel edges)
- Demo page (`/node-graph`) with a live three-stage precision pipeline

#### Execution Engine (Phase 7C) — `node-graph` feature

- **Refuse-to-fire numerics contract**: executing a `Lossy` or
  `Incompatible` edge is a runtime error in a structured
  `ExecutionReport` — never a silent narrowing; failures skip
  transitively downstream nodes; cycles fail structurally
- `Value` runtime data type: `Integer(i128)`, `Decimal`, `Arbitrary`
  (high-precision), `Text`, `Bool`, and an open `Custom(Arc<dyn
  CustomValue>)` hatch; strict `matches(&PortType)` range/scale checks;
  serializes for result export (numerics as precision-preserving strings)
- `NodeOp` trait + Kahn topological ordering + `Engine::build/execute`:
  unconnected inputs fail (no defaults), ops are held to their declared
  output port types (`PortTypeMismatch` / `OutputCountMismatch`)
- Built-in pure node library (`nodes/`): `Constant` (derived or declared
  port type), precision-preserving arithmetic (Add/Sub at max scale, Mul
  at the exact-product scale with a 28-digit ceiling, Div at the widest
  decimal, checked integer ops with `IntegerOverflow`/`DivideByZero`),
  and the sanctioned conversion nodes — `RescaleDecimal` (banker's),
  `IntegerCast` (range-checked), `IntToDecimal` / `DecimalToInt` — the
  only places precision changes
- Demo (`/node-graph`): **Run** button executing the graph, structured
  execution report rendering, and JSON result export
- Pure kernel discipline: `value.rs`, `exec.rs`, `nodes/` have zero
  Leptos/wasm references (natively testable)

## [0.7.0] - 2026-03-08

### Added

#### Theme System Foundation (Phase 6 Complete)
- **Cow<'static, str> migration** - All string props migrated from `String` to `Cow<'static, str>` for zero-copy efficiency
- **8 new color palettes** - Rose, Amber, Emerald, Sky, Fuchsia, Lime, Slate, Stone
- **ThemeBuilder** - Fluent API for constructing custom themes with live preview
- **WCAG 2.1 AA validation** - Automatic contrast ratio checking for text/background combinations

#### CSS Variable Injection
- `--mingot-*` namespace covering colors, surfaces, spacing, radius, shadows, borders, layout, typography
- Auto color scheme with system preference detection (`prefers-color-scheme`)
- Shadow CSS variables (`--mingot-shadow-xs` through `--mingot-shadow-xl`) with individual ThemeBuilder setters
- BorderScale tokens (`--mingot-border-width`, `--mingot-border-style`)
- LayoutTokens (`--mingot-container-xs` through `--mingot-container-xl`)

#### Theme Presets & Customization
- **5 built-in theme presets** - Default, Dark, Industrial, Scientific, Financial
- **ThemeOverride component** - Scoped subtree theme customization
- **Design tokens export/import** via `theme-tokens` feature flag (JSON round-trip)

#### Demo Site
- Theming demo pages with live preset switching
- ThemeBuilder playground with color palette display
- Interactive theme customization examples

### Changed
- Demo site CSS vars migrated to `--mingot-*` namespace
- Version badge updated to v0.7.0

### Dependencies
- leptos_router 0.8.9 → 0.8.10
- rust_decimal 1.39.0 → 1.40.0
- wasm-bindgen-test 0.3.55 → 0.3.64
- actions/cache v4 → v5, actions/checkout v4 → v6

---

## [0.6.1] - 2026-02-14

### Added

#### Parameter Manipulation Components (Phase 5 Complete)
- **ParameterSlider** - High-precision slider with string-based values
  - Linear and logarithmic scale support
  - Configurable marks with labels
  - Keyboard navigation with modifier key multipliers (Shift=10x, Ctrl=100x)
  - Integrated value input for precise entry
  - All NumberInputPrecision types supported
- **ParameterGrid** - Multiple parameter sliders in organized layout
  - Preset save/load functionality
  - Parameter grouping with collapsible sections
  - Vertical, horizontal, and grid layout modes
  - Real-time value synchronization
- **ParameterTree** - PyQtGraph-style hierarchical parameter editor
  - Type-aware editors (string, number, bool, color, enum, action)
  - Expand/collapse groups with search filtering
  - Keyboard navigation and accessibility support
  - Value serialization via `tree_to_values()` helper

### Fixed

#### Demo Site
- Demo preview containers now full-width for slider components
- Dark mode backgrounds for sidebar nav-links
- Dark mode backgrounds for AngleInput, FractionInput, UnitInput, ComplexNumberInput, UncertaintyInput
- "Show code" button now uses Mingot Button component
- SymbolPalette demos now all show selection feedback
- Radio component label no longer jumps when selected
- ParameterTree demo shows visual feedback for actions
- Popover demo no longer double-toggles on click
- Import statement styling in component documentation pages

---

## [0.6.0] - 2026-01-20

### Added

#### Scientific Input Components (Phase 4 Complete)
- **AngleInput** - Degrees, radians, gradians with visual arc preview
- **FractionInput** - Numerator/denominator with auto-simplification
- **UnitInput** - Physical units with conversion (Length, Mass, Time, Temperature, Data)
- **ComplexNumberInput** - Rectangular and polar form support
- **UncertaintyInput** - Value ± error with multiple display formats
- **IntervalInput** - Min/max bounds with open/closed notation
- **CoordinateInput** - 2D/3D Cartesian, Polar, Spherical, Cylindrical
- **PointLocator** - Drag-and-drop point positioning on canvas

#### NumberInput Advanced Controls
- Increment/decrement buttons with precision-aware stepping
- Mouse wheel support (`allow_mouse_wheel` prop)
- Copy/paste with automatic format detection
- Drag-to-select precision indicators
- Context menu for format conversion
- Undo/redo for value changes

---

## [0.5.0] - 2026-01-15

### Added

#### Gap Analysis Components (Mantine Parity)
- **Slider** - Single value selection with customizable marks
- **RangeSlider** - Range selection with two draggable thumbs
- **SegmentedControl** - Radio-like segmented button group
- **FileInput** - File selection with drag-and-drop support
- **PinInput** - PIN/OTP code entry with auto-focus
- **Pagination** - Page navigation with customizable boundaries

#### NumberInput Display Features
- Thousand separators (1,234,567)
- Scientific notation formatting (1.23e8)
- Engineering notation (123.4e6) - exponents divisible by 3
- Locale-aware formatting (US, EU, Swiss, Indian)
- Precision indicators showing type and significant digit limits
- Overflow warning when approaching precision limits

---

## [0.4.0] - 2026-01-05

### Added

#### Demo Site
- Interactive component documentation site (Storybook-like)
- Live demos with syntax-highlighted code examples
- Props documentation tables for all components
- Dark/light theme toggle with smooth transitions
- Netlify deployment configuration
- Hot-reload development environment (`demo/` directory)

#### New Components
- **Loader** - Loading spinner with Oval, Dots, and Bars variants
- **Skeleton** - Loading placeholder with shimmer animation
- **SkeletonText** - Multi-line text skeleton helper
- **PasswordInput** - Password field with visibility toggle
- **ActionIcon** - Icon-only button with multiple variants
- **Burger** - Hamburger menu button with animated transform
- **LoadingOverlay** - Full overlay with centered loader

#### Theme System
- CSS variable injection for external styling integration
- Improved dark mode color contrast
- Smooth theme transition animations

### Changed
- Demo site now shows v0.4.0 version badge

## [0.3.0] - 2025-12-XX

### Added
- `NumberInputPrecision::Arbitrary` mode using rust_decimal
- `high-precision` feature flag for optional rust_decimal dependency
- 8 unit tests for arbitrary precision validation
- Support for 28-29 significant digits with exact decimal arithmetic

### Changed
- Updated documentation with rust_decimal examples
- Feature flag patterns for zero-cost abstraction when disabled

## [0.2.0] - 2025-11-XX

### Added
- **NumberInput** component with high-precision support
  - U64, U128, I64, I128 precision types
  - Decimal(u32) for fixed decimal places
  - Real-time validation with ParseError feedback
  - Character-level input filtering
- Validation framework for overflow/underflow detection
- 6 precision-specific unit tests
- HIGH_PRECISION_PROPOSAL.md documentation

## [0.1.0] - 2025-XX-XX

### Added
- Initial release with core Mantine-inspired components
- Theme system with light/dark mode support
- 40+ UI components including:
  - Core: Button, Text, Stack, Group, Container, Divider
  - Form: Input, Textarea, Checkbox, Radio, Select, Switch
  - Layout: AppShell, Card, Grid, Header, Paper, Navbar
  - Navigation: Breadcrumbs, Tabs
  - Overlay: Modal, Drawer, Popover, Tooltip
  - Feedback: Alert, Progress, Badge, Notification
  - Data Display: Accordion, Avatar, Table, Stats, RingProgress
