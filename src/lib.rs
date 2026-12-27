// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Mingot - The Leptos UI library for applications that demand mathematical precision
//!
//! Mingot provides high-precision UI components for scientific computing, financial applications,
//! and mathematical software. Built with first-class support for u64/u128/i64/i128 precision
//! integers and 28–29 significant-digit decimals via rust_decimal integration, plus a
//! precision-aware node-graph editor and execution engine (`node-graph` feature).
//!
//! ## Why Mingot?
//!
//! Most web UI libraries stop at JavaScript's Number type (safe integers up to 2^53 - 1).
//! Mingot goes beyond with:
//!
//! - **NumberInput** supporting u64, u128, i64, i128, and bounded high-precision decimals
//! - **Zero silent precision loss** throughout the component lifecycle
//! - **Type-safe validation** with detailed error types
//! - **rust_decimal integration** for 128-bit decimal arithmetic (96-bit mantissa,
//!   28–29 significant digits — bounded precision, not arbitrary-precision)
//!
//! ## Precision Without Compromise
//!
//! ```rust,ignore
//! use mingot::prelude::*;
//!
//! // High-precision number input
//! <NumberInput
//!     precision=NumberInputPrecision::U64
//!     label="Large Integer"
//!     on_valid_change=Callback::new(move |result| {
//!         // Supports values up to 18,446,744,073,709,551,615
//!     })
//! />
//! ```
//!
//! # Quick Start
//!
//! ```rust,no_run
//! use leptos::prelude::*;
//! use mingot::prelude::*;
//!
//! #[component]
//! fn App() -> impl IntoView {
//!     view! {
//!         <MingotProvider>
//!             <Container>
//!                 <Stack spacing="md">
//!                     <Text size=TextSize::Xl weight=TextWeight::Bold>
//!                         "Welcome to Mingot"
//!                     </Text>
//!                     <Button variant=ButtonVariant::Filled on_click=Callback::new(move |_| {})>
//!                         "Click me"
//!                     </Button>
//!                 </Stack>
//!             </Container>
//!         </MingotProvider>
//!     }
//! }
//! ```

//!
//! ## Features
//!
//! Mingot uses additive feature flags. Rendering modes are mutually
//! exclusive at use time; precision and token features are opt-in:
//!
//! - `csr` (default): client-side rendering via Leptos
//! - `ssr`: server-side rendering via Leptos
//! - `hydrate`: hydration for SSR apps
//! - `high-precision`: enables `NumberInputPrecision::Arbitrary` via
//!   [`rust_decimal`](https://docs.rs/rust_decimal) (128-bit, 28-29 significant digits)
//! - `theme-tokens`: serde JSON export/import of design tokens
//! - `node-graph`: precision-aware node-graph editor (`NodeCanvas` etc.) and the
//!   pure-Rust execution engine (`Engine`, `NodeOp`, `Value`), including built-in
//!   arithmetic and conversion nodes. Its `src/node_graph` kernel (`value`, `exec`,
//!   `nodes`) carries zero Leptos/wasm-bindgen dependencies.
//!
//! ## Echo-back component API convention
//!
//! Components follow the doctrine **read-signals in, intent-callbacks out**:
//! controlled value props take `ReadSignal<T>` (never `RwSignal<T>`), and user
//! intents fire `Option<Callback<T>>` callbacks. The parent owns state; the
//! component keeps an internal echo signal synced from the prop and never writes
//! the external signal.
//!
//! Pass the bare `ReadSignal` for an optional value prop (Leptos's prop macro
//! expects `T` for `Option<T>` props — do not wrap in `Some(..)`):
//!
//! ```rust,no_run
//! use leptos::prelude::*;
//! use mingot::{MingotProvider, Switch};
//!
//! #[component]
//! fn App() -> impl IntoView {
//!     let (enabled, set_enabled) = signal(false);
//!     view! {
//!         <MingotProvider>
//!             <Switch
//!                 checked=enabled
//!                 on_change=Callback::new(move |v: bool| set_enabled.set(v))
//!             />
//!         </MingotProvider>
//!     }
//! }
//! ```
//!
//! ## Precision node graphs (`node-graph`)
//!
//! Three-valued connection verdicts (`Ok` / `Lossy` / `Incompatible`) govern
//! *drawing* connections; execution enforces **refuse-to-fire numerics** —
//! running a lossy or incompatible edge produces a structured `ExecError`
//! refusal in the `ExecutionReport`, never a silent narrowing. Explicit
//! conversion nodes (`RescaleDecimal`, `IntegerCast`, `IntToDecimal`,
//! `DecimalToInt`) are the only sanctioned precision change.
//!
//! ```rust,no_run
//! # #[cfg(feature = "node-graph")] {
//! use std::collections::BTreeMap;
//! use rust_decimal::Decimal;
//! use mingot::node_graph::{
//!     AddDecimal, Constant, Connection, Engine, NodeGraph, NodeId, NodeOp, NodeOutcome, Value,
//! };
//!
//! let c0 = Constant::new(Value::Decimal(Decimal::new(15, 1))).unwrap();
//! let c1 = Constant::new(Value::Decimal(Decimal::new(25, 1))).unwrap();
//! let add = AddDecimal::new(1, 1);
//!
//! let mut graph = NodeGraph::new();
//! graph.add_node(NodeId(0), c0.definition().clone());
//! graph.add_node(NodeId(1), c1.definition().clone());
//! graph.add_node(NodeId(2), add.definition().clone());
//! graph.connect(Connection::new(NodeId(0), 0, NodeId(2), 0));
//! graph.connect(Connection::new(NodeId(1), 0, NodeId(2), 1));
//!
//! let mut ops: BTreeMap<NodeId, Box<dyn NodeOp>> = BTreeMap::new();
//! ops.insert(NodeId(0), Box::new(c0));
//! ops.insert(NodeId(1), Box::new(c1));
//! ops.insert(NodeId(2), Box::new(add));
//!
//! let report = Engine::build(graph, ops).unwrap().execute();
//! assert!(report.is_success());
//! assert_eq!(report.outcomes[&NodeId(2)], NodeOutcome::Executed);
//! # }
//! ```
//!
//! ## Error handling
//!
//! Errors live with their domain rather than in a single crate-wide
//! `error.rs` (several domains are feature-gated): [`ValidationError`] for
//! form-style validation, `ExecError` in `node_graph::exec` for the
//! execution engine (refuse-to-fire numerics), and `FractionError` /
//! `IntervalError` / `FormulaParseError` alongside their components and
//! parsers. All are `thiserror` error types. Constructors and parsers
//! return structured errors for the conditions they validate — note this
//! is a per-API guarantee, not a blanket one: known remaining panic
//! surfaces (e.g. `Fraction::from_mixed` multiplication overflow at the
//! `i64` extremes) are tracked in the audit document.

// `extra_unused_lifetimes` is emitted by clippy on code generated by Leptos's
// `TypedBuilder` derive (via `#[component]`), not on Mingot's own source. It
// cannot be fixed in our code; it is third-party macro noise that began firing
// on nightly >= 1.98. Allow it crate-wide so `-D warnings` stays meaningful for
// lints we can actually act on.
#![allow(clippy::extra_unused_lifetimes)]

pub mod components;
pub mod theme;
pub mod utils;
pub mod validation;

/// Precision-aware node graph editor (Phase 7). Enable with the `node-graph` feature.
#[cfg(feature = "node-graph")]
pub mod node_graph;

// Re-export commonly used components
pub use components::*;
pub use theme::{
    use_color_scheme, use_color_scheme_toggle, use_set_color_scheme, use_theme, ActiveColorScheme,
    ColorSchemeMode, MingotProvider, Theme, ThemeBuilder, ThemeContext, ThemeOverride,
};
pub use validation::{ValidationError, ValidationResult, Validator};

// Re-export leptos for convenience
pub use leptos;

/// Prelude module with commonly used imports
pub mod prelude {
    pub use crate::components::*;
    #[cfg(feature = "node-graph")]
    pub use crate::node_graph::{
        CanvasPoint, Connection, NodeCanvas, NodeDefinition, NodeGraph, NodeId, PendingConnection,
        PortDef, PortType, Viewport,
    };
    pub use crate::theme::{
        use_color_scheme, use_color_scheme_toggle, use_set_color_scheme, ActiveColorScheme,
        ColorSchemeMode, MingotProvider, Theme, ThemeBuilder, ThemeOverride,
    };
    pub use crate::validation::{self, ValidationError, ValidationResult, Validator};
}
