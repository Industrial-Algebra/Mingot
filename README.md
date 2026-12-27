# Mingot

**The Leptos UI library for applications that demand mathematical precision.**

[![Crates.io](https://img.shields.io/crates/v/mingot)](https://crates.io/crates/mingot)
[![Documentation](https://docs.rs/mingot/badge.svg)](https://docs.rs/mingot)
[![License](https://img.shields.io/crates/l/mingot)](LICENSE)

## Why Mingot?

Most web UI libraries are built for consumer applications where precision stops at JavaScript's `Number` type (safe integers up to 2^53 - 1). **Mingot is different.**

Built for scientific computing, financial applications, and mathematical software, Mingot provides first-class support for:

- **u64, u128** precision integers
- **High-precision decimals** via [rust_decimal](https://docs.rs/rust_decimal) (128-bit, 96-bit mantissa, 28–29 significant digits — bounded precision)
- **High-precision decimals** with configurable decimal places
- **Zero precision loss** in user input and display

### The Problem with Standard UI Libraries

```javascript
// JavaScript Number precision limits
9007199254740992 + 1  // 9007199254740992 (WRONG!)
0.1 + 0.2             // 0.30000000000000004 (WRONG!)
```

HTML5 `<input type="number">` inherits these limitations, making standard UI libraries unsuitable for applications requiring mathematical rigor.

### The Mingot Solution

```rust
// Mingot NumberInput with u64 precision
<NumberInput
    precision=NumberInputPrecision::U64
    label="Transaction ID"
    on_valid_change=Callback::new(move |result| {
        // result: Result<String, ParseError>
        // Supports values up to 18,446,744,073,709,551,615
    })
/>

// Arbitrary precision with rust_decimal (requires high-precision feature)
<NumberInput
    precision=NumberInputPrecision::Arbitrary
    label="High-Precision Calculation"
    on_valid_change=Callback::new(move |result: Result<String, ParseError>| {
        // Up to 28-29 significant digits with exact decimal arithmetic
    })
/>
```

## Core Philosophy

**Precision First, Everything Else Second**

1. **No Compromises on Accuracy**: Every component that handles numeric data supports high-precision mathematics
2. **Type Safety**: Rust's type system prevents precision loss at compile time
3. **Validation at Input**: Real-time validation ensures invalid values never enter your system
4. **Bounded High Precision**: Optional rust_decimal integration for 28–29 significant-digit decimal arithmetic

## Features

### Ultra-Precision Components

- **NumberInput**: u64, u128, i64, i128, and high-precision decimal input (28–29 significant digits with rust_decimal)
- **More precision components coming**: DateInput with nanosecond precision, financial calculators, scientific notation support

### Standard UI Components

Mingot also provides all the components you need for building complete applications:

- **Layout**: Container, Stack, Group, Grid, AppShell
- **Forms**: Input, Textarea, Select, Checkbox, Radio, Switch
- **Navigation**: Navbar, Menu, Breadcrumbs, Tabs
- **Feedback**: Alert, Banner, Modal, Drawer, Notification
- **Data Display**: Table, Card, Badge, Avatar, Stats
- **Typography**: Text with full theming support

### Developer Experience

- **Type-Safe**: Built with Rust for compile-time safety
- **Reactive**: Leverages Leptos's fine-grained reactivity
- **Themeable**: Comprehensive theming system inspired by Mantine UI
- **Well Documented**: Extensive docs with real-world examples
- **Tested**: Comprehensive test suite with precision-focused tests

## Installation

Add Mingot to your `Cargo.toml` (requires Leptos 0.8; note that controlled value props take `ReadSignal`, see [Echo-Back Component API](#echo-back-component-api)):

```toml
[dependencies]
mingot = "0.8"
leptos = "0.8"

# Optional: high-precision rust_decimal support (28–29 significant digits)
mingot = { version = "0.8", features = ["high-precision"] }

# Optional: precision node-graph editor + pure-Rust execution engine
mingot = { version = "0.8", features = ["node-graph"] }
```

## Quick Start

### Basic Application

```rust
use leptos::prelude::*;
use mingot::prelude::*;

#[component]
fn App() -> impl IntoView {
    view! {
        <MingotProvider>
            <Container>
                <Stack spacing="md">
                    <Text size=TextSize::Xl weight=TextWeight::Bold>
                        "Welcome to Mingot"
                    </Text>
                    <Button variant=ButtonVariant::Filled>
                        "Click me"
                    </Button>
                </Stack>
            </Container>
        </MingotProvider>
    }
}
```

### High-Precision Number Input

```rust
use leptos::prelude::*;
use mingot::prelude::*;

#[component]
fn PrecisionDemo() -> impl IntoView {
    let (value, set_value) = create_signal(None::<u64>);
    let (error, set_error) = create_signal(None::<String>);

    view! {
        <NumberInput
            precision=NumberInputPrecision::U64
            label="Enter a large integer"
            description="Supports values up to 18,446,744,073,709,551,615"
            on_valid_change=Callback::new(move |result: Result<String, ParseError>| {
                match result {
                    Ok(val) => {
                        if let Ok(num) = val.parse::<u64>() {
                            set_value.set(Some(num));
                            set_error.set(None);
                        }
                    }
                    Err(e) => {
                        set_error.set(Some(e.to_string()));
                    }
                }
            })
        />

        {move || value.get().map(|v| view! {
            <Text>"Parsed value: " {v.to_string()}</Text>
        })}

        {move || error.get().map(|e| view! {
            <Text color="red">{e}</Text>
        })}
    }
}
```

### Decimal Precision

```rust
<NumberInput
    precision=NumberInputPrecision::Decimal(14)
    label="Volatility"
    description="14 decimal places of precision"
    allow_decimal=true
    min="0"
    max="1"
/>
```

## Use Cases

Mingot is built for applications where precision matters:

### Financial Applications
- Trading platforms with high-frequency calculations
- Cryptocurrency wallets and exchanges
- Accounting software with exact decimal arithmetic
- Risk modeling and portfolio management

### Scientific Computing
- Physical simulations requiring numerical stability
- Statistical analysis with large datasets
- Computational chemistry and physics
- Climate modeling and environmental science

### Engineering & CAD
- Computer-aided design with precise measurements
- Structural analysis and finite element methods
- Manufacturing tolerances and specifications
- Aerospace and automotive engineering calculations

### Mathematical Software
- Computer algebra systems
- Theorem provers and verification tools
- Educational mathematics platforms
- Research and academic applications

## Component Documentation

### NumberInput (Precision Component)

The flagship component of Mingot, designed for high-precision numeric input.

**Precision Types**:
```rust
pub enum NumberInputPrecision {
    U64,           // Unsigned 64-bit (0 to 18,446,744,073,709,551,615)
    U128,          // Unsigned 128-bit (massive range)
    I64,           // Signed 64-bit
    I128,          // Signed 128-bit
    Decimal(u32),  // Fixed decimal places (e.g., Decimal(8) for financial)
    Arbitrary,     // Full rust_decimal precision, 28 fractional digits (requires feature)
}
```

**Error Handling**:
```rust
pub enum ParseError {
    InvalidFormat(String),
    Overflow(String),
    Underflow(String),
    TooManyDecimals(u32),
    NegativeNotAllowed,
    DecimalNotAllowed,
}
```

**Full API**:
```rust
<NumberInput
    // Precision configuration
    precision=NumberInputPrecision::U64
    min="0"
    max="1000000"

    // Value handling
    value=number_value           // RwSignal<String>
    on_change=on_raw_change      // Callback<String>
    on_valid_change=on_validated // Callback<Result<String, ParseError>>

    // Validation
    allow_negative=false
    allow_decimal=false
    allow_scientific=false

    // Display (coming in Phase 2/3)
    format=NumberInputFormat::Thousand  // 1,234,567
    decimal_separator='.'
    thousand_separator=','

    // Standard form props
    variant=InputVariant::Default
    size=InputSize::Md
    label="Field Label"
    description="Helper text"
    error="Error message"
    placeholder="0"
    disabled=false
    required=false
/>
```

### Standard Components

For complete documentation of all standard components (Button, Input, Select, etc.), see the [full component documentation](COMPONENTS.md).

## Echo-Back Component API

Since v0.8.0, Mingot components follow one state-ownership rule:
**read-signals in, intent-callbacks out**. The parent owns state; the component
never writes a parent's signal. Controlled value props accept `Option<ReadSignal<T>>`
and pair with an intent callback (`on_change`, `on_close`, etc.). Omitting the
prop makes the component uncontrolled (its own internal signal).

```rust
use leptos::prelude::*;
use mingot::{Switch, Textarea};

let (checked, set_checked) = signal(false);
let (text, set_text) = signal(String::new());

view! {
    // Optional<ReadSignal<T>> props take the bare ReadSignal — do NOT pass Some(..).
    <Switch
        checked=checked
        on_change=Callback::new(move |v: bool| set_checked.set(v))
    />
    // WriteSignal does not implement Fn: close over `set` inside the closure.
    <Textarea
        value=text
        on_change=Callback::new(move |v: String| set_text.set(v))
    />
}
```

## Precision Node Graphs (v0.8.0)

Enable with `features = ["node-graph"]`. Mingot ships a precision-aware
node-graph editor (`NodeCanvas`, `Node`, `NodePort`, `NodeConnection`) and a
**pure-Rust execution kernel** (`src/node_graph/{value,exec}.rs` and `nodes/`
contain zero Leptos/wasm-bindgen dependencies — usable headlessly, e.g. on a server).

Three layered laws:

1. **Pure kernel / thin shell** — `NodeGraph` and `Engine` are plain Rust, JSON-serializable, and engine runs return a serializable-friendly `ExecutionReport`.
2. **Precision lattice** — typed ports (`Integer(IntKind)`, `Decimal(u32)`, `Arbitrary`, `Text`, `Bool`) classify connections as `ConnectionVerdict::{Ok, Lossy, Incompatible}` when *drawing*.
3. **Refuse-to-fire numerics** — *executing* a `Lossy` or `Incompatible` edge is a structured `ExecError::RefusedLossyEdge` / `PortTypeMismatch` refusal in the report, **never a silent narrowing**. Explicit conversion nodes (`RescaleDecimal`, `IntegerCast`, `IntToDecimal`, `DecimalToInt`) are the only sanctioned precision change. Arithmetic checks overflow (`IntegerOverflow`, `DecimalOverflow`); duplicate producers are rejected at `Engine::build` and reported by `validate()`.

Built-in nodes: `Constant`, `AddDecimal`/`SubDecimal` (exact decimal scale math), `MulDecimal`/`DivDecimal` (28-digit quotient), checked integer `Add/Sub/Mul/Div/ModInteger`, and the four conversion nodes. Custom domain values travel via `Value::Custom(CustomValueBox)` and custom operations implement `NodeOp` (see `src/node_graph/exec.rs`).

```rust
use std::collections::BTreeMap;
use rust_decimal::Decimal;
use mingot::node_graph::{
    AddDecimal, Constant, Connection, Engine, NodeGraph, NodeId, NodeOp, NodeOutcome, Value,
};

let c0 = Constant::new(Value::Decimal(Decimal::new(15, 1))).unwrap(); // 1.5
let c1 = Constant::new(Value::Decimal(Decimal::new(25, 1))).unwrap(); // 2.5
let add = AddDecimal::new(1, 1);

let mut graph = NodeGraph::new();
graph.add_node(NodeId(0), c0.definition().clone());
graph.add_node(NodeId(1), c1.definition().clone());
graph.add_node(NodeId(2), add.definition().clone());
graph.connect(Connection::new(NodeId(0), 0, NodeId(2), 0));
graph.connect(Connection::new(NodeId(1), 0, NodeId(2), 1));

let mut ops: BTreeMap<NodeId, Box<dyn NodeOp>> = BTreeMap::new();
ops.insert(NodeId(0), Box::new(c0));
ops.insert(NodeId(1), Box::new(c1));
ops.insert(NodeId(2), Box::new(add));

let report = Engine::build(graph, ops).unwrap().execute();
assert!(report.is_success());
assert_eq!(report.outcomes[&NodeId(2)], NodeOutcome::Executed);
// Value at (NodeId(2), 0) is Decimal(4.0); export graph JSON with
// mingot::node_graph::{to_json, from_json}.
```

## Theming

Mingot includes a comprehensive theming system:

```rust
use mingot::{MingotProvider, ThemeBuilder, ColorSchemeMode};

let custom_theme = ThemeBuilder::new()
    .color_scheme(ColorSchemeMode::Dark)
    .primary_color("blue")
    .build();

view! {
    <MingotProvider theme=custom_theme>
        // Your app
    </MingotProvider>
}
```

## Roadmap

Mingot's development is organized around enhancing precision capabilities while maintaining a complete component library.

### Phase 1: Foundation ✅
- NumberInput with stdlib precision types (u64, u128, i64, i128, decimal)
- Input filtering and validation
- ParseError type system
- Comprehensive test coverage

### Phase 2: High-Precision Decimals ✅ (named "Arbitrary Precision" historically)
- Optional `rust_decimal` dependency via feature flag
- `NumberInputPrecision::Arbitrary` mode (bounded: 28–29 significant digits)
- Zero-cost abstraction when feature disabled

### Phase 3: Demo Site & Display Features ✅
- Interactive component documentation site
- Thousand separators, scientific/engineering notation
- Locale-aware formatting (US, EU, Swiss, Indian)
- Precision indicators and overflow warnings
- Gap analysis components (Slider, RangeSlider, SegmentedControl, FileInput, PinInput, Pagination)

### Phase 4: Scientific Input Components ✅ (v0.6.0)
- **AngleInput**: Degrees, radians, gradians with visual preview
- **FractionInput**: Numerator/denominator with auto-simplification
- **UnitInput**: Physical units with conversion (length, mass, time, temperature, data)
- **ComplexNumberInput**: Rectangular and polar forms
- **UncertaintyInput**: Value ± error with multiple display formats
- NumberInput increment controls with modifier keys (Shift=10x, Ctrl=100x)
- Enhanced paste handling and undo/redo support

### Phase 5: Mathematical Expression & Data Entry ✅ (v0.6.1)
- EquationEditor with LaTeX/MathML output
- MatrixInput, VectorInput, TensorInput
- Parameter manipulation (Mathematica-style)

### Phase 6: Theme System & Custom Themes ✅ (v0.7.0)
- CSS custom properties (`--mingot-*`), `ThemeBuilder`, five presets
- WCAG 2.1 AA contrast validation; optional JSON token import/export (`theme-tokens`)

### Phase 7: Precision Node-Based Network UI ✅ (v0.8.0)
- **7A**: headless precision-graph model, cycle detection, precision-flow verdicts, versioned serde JSON
- **7B**: interactive `NodeCanvas` editor with pan/zoom, drag-to-connect, keyboard accessibility
- **7C**: pure-Rust execution engine (`Engine`, `NodeOp`), exact decimal arithmetic, conversion nodes, built-in arithmetic

### Phases 8–9 (Future): VFX Extension, Visualization & Analysis
See [ROADMAP.md](ROADMAP.md) for detailed feature specifications and 1.0.0 criteria.

## Architecture

### Precision-First Design Principles

1. **No Silent Precision Loss**: Components never silently coerce to lower precision
2. **Explicit Validation**: All precision conversions are explicit and validated
3. **Type-Safe Boundaries**: Rust's type system enforces precision constraints
4. **User-Visible Errors**: Precision errors surface immediately with clear messages

### Component Patterns

All Mingot components follow patterns documented in [COMPONENT_GUIDELINES.md](COMPONENT_GUIDELINES.md):

- Concrete `Callback<T>` types (not generics)
- Comprehensive HTML5 attribute support
- Consistent variant and size enums
- Themeable with StyleBuilder
- Tested with real-world integration

## Testing

Mingot includes extensive test coverage with special focus on precision:

```bash
# Run all tests
cargo test

# Run precision-specific tests
cargo test number_input

# Run with the high-precision stack enabled
cargo test --features high-precision
```

Current test suite:
- 195 passing tests
- Comprehensive precision tests for NumberInput and scientific components
- Overflow/underflow detection
- Decimal place validation
- Input filtering verification
- Complex number, fraction, uncertainty, and unit conversion tests

## Contributing

Mingot is built for the Industrial Algebra ecosystem but welcomes contributions from anyone building precision-critical applications.

### Development Priorities

1. **Precision Components**: New components for high-precision numeric input
2. **Node-Graph Library**: Broader built-in node coverage for the execution engine
3. **Domain-Specific Tools**: Financial, scientific, and engineering-focused components
4. **Performance**: Optimizing precision operations for real-time applications

### Getting Started

```bash
# Clone the repository
git clone https://github.com/Industrial-Algebra/Mingot.git
cd Mingot

# Run tests
cargo test

# Run examples
cargo run --example precision_demo

# Build documentation
cargo doc --open
```

## Real-World Examples

### Cryptocurrency Exchange

```rust
// Handling Satoshi values (Bitcoin's smallest unit)
<NumberInput
    precision=NumberInputPrecision::U64
    label="Amount (Satoshis)"
    description="1 BTC = 100,000,000 Satoshis"
    min="0"
    max="2100000000000000"  // Total Bitcoin supply in Satoshis
/>
```

### Scientific Simulation

```rust
// Physical constants requiring high precision
<NumberInput
    precision=NumberInputPrecision::Decimal(20)
    label="Planck Constant (J⋅s)"
    description="6.62607015 × 10⁻³⁴"
    allow_scientific=true
/>
```

### Financial Trading

```rust
// Stock price with 4 decimal places (standard)
<NumberInput
    precision=NumberInputPrecision::Decimal(4)
    label="Limit Price"
    description="USD per share"
    min="0"
/>
```

## Performance

Mingot's precision components are optimized for real-time applications:

- **Input latency**: < 16ms (60 FPS responsive)
- **Validation overhead**: Minimal (stdlib parsing is fast)
- **WASM binary size**: Optimized with LTO and opt-level='z'
- **High-precision stack**: Zero-cost when the feature is disabled

## Browser Compatibility

- **Desktop**: Chrome, Firefox, Safari, Edge (latest 2 versions)
- **Mobile**: iOS Safari, Chrome Mobile
- **WASM**: All browsers with WebAssembly support

## License

Mingot is licensed under the **Apache License, Version 2.0**
([LICENSE-APACHE](LICENSE-APACHE)). Apache-2.0 is a permissive OSS license
with an express patent grant — suitable for enterprise and commercial use.

Every source file carries the header:

```text
// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0
```

### Contributor License Agreement

Contributions are welcome. All contributors must sign the
[Industrial Algebra CLA](https://github.com/Industrial-Algebra/.github/blob/main/CLA.md);
see [CONTRIBUTING.md](CONTRIBUTING.md). The CLA grants IA the right to
relicense contributions, covering all IA projects with a single signature.

### Historical note

Mingot v0.7.0 and earlier were published as `MIT OR Apache-2.0`; those
released versions retain their original license permanently. Current
development is Apache-2.0 only.

## Acknowledgments

- **Mantine UI**: API design inspiration
- **Leptos**: Reactive foundation
- **rust_decimal**: Bounded-precision decimal arithmetic (96-bit mantissa, 28–29 significant digits)
- **Industrial Algebra**: Primary development and use cases

## Links

- **Documentation**: https://docs.rs/mingot
- **Crate**: https://crates.io/crates/mingot
- **Repository**: https://github.com/Industrial-Algebra/Mingot
- **Amari** (ecosystem): https://github.com/Industrial-Algebra/Amari
- **Leptos**: https://leptos.dev

---

**Built with precision. Built for science.**
