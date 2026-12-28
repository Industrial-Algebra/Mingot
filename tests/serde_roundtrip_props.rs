// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Serde round-trip property tests (ROADMAP 1.0.0 quality gate):
//! node graphs (`node-graph` feature) and design tokens (`theme-tokens`).

#[cfg(feature = "node-graph")]
mod node_graph_props {
    use std::collections::HashSet;

    use mingot::node_graph::{
        from_json, to_json, Connection, IntKind, NodeDefinition, NodeGraph, NodeId, PortDef,
        PortType, SCHEMA_VERSION,
    };
    use proptest::prelude::*;
    use proptest::test_runner::Config;

    fn arb_port_type() -> impl Strategy<Value = PortType> {
        #[cfg(not(feature = "high-precision"))]
        let s = prop_oneof![
            (0..4u8).prop_map(|i| PortType::Integer(match i {
                0 => IntKind::U64,
                1 => IntKind::U128,
                2 => IntKind::I64,
                _ => IntKind::I128,
            })),
            (0u32..=29u32).prop_map(PortType::Decimal),
            Just(PortType::Text),
            Just(PortType::Bool),
        ];
        #[cfg(feature = "high-precision")]
        let s = prop_oneof![
            (0..4u8).prop_map(|i| PortType::Integer(match i {
                0 => IntKind::U64,
                1 => IntKind::U128,
                2 => IntKind::I64,
                _ => IntKind::I128,
            })),
            (0u32..=29u32).prop_map(PortType::Decimal),
            Just(PortType::Text),
            Just(PortType::Bool),
            Just(PortType::Arbitrary),
        ];
        s
    }

    fn arb_port() -> impl Strategy<Value = PortDef> {
        ("[a-z_][a-z0-9_]{0,15}", arb_port_type())
            .prop_map(|(name, port_type)| PortDef::new(name, port_type))
    }

    fn arb_definition() -> impl Strategy<Value = NodeDefinition> {
        (
            "[A-Za-z][A-Za-z0-9 _-]{0,20}",
            prop::collection::vec(arb_port(), 0..6),
            prop::collection::vec(arb_port(), 0..6),
        )
            .prop_map(|(title, inputs, outputs)| NodeDefinition::new(title, inputs, outputs))
    }

    /// Strategy for graphs: 1..12 nodes with distinct ids and 0..24 candidate
    /// connections (only those `NodeGraph::connect` accepts are kept).
    fn arb_graph() -> impl Strategy<Value = NodeGraph> {
        (
            prop::collection::vec(arb_definition(), 1..12),
            prop::collection::vec(any::<prop::sample::Index>(), 0..24),
            prop::collection::vec(any::<prop::sample::Index>(), 0..24),
        )
            .prop_flat_map(|(defs, from_idx, to_idx)| {
                let mut base = NodeGraph::new();
                let mut ids: Vec<u64> = Vec::new();
                // Deterministic distinct ids (hash-ish spacing from index).
                for (i, def) in defs.into_iter().enumerate() {
                    let id = (i as u64).wrapping_mul(1_000_003) + 7;
                    base.add_node(NodeId(id), def);
                    ids.push(id);
                }
                let cands: Vec<Connection> = from_idx
                    .iter()
                    .zip(to_idx.iter())
                    .filter_map(|(fi, ti)| {
                        let fi = fi.index(ids.len());
                        let ti = ti.index(ids.len());
                        let from_id = ids[fi];
                        let to_id = ids[ti];
                        let from_out = base.node(NodeId(from_id))?.outputs.len();
                        let to_in = base.node(NodeId(to_id))?.inputs.len();
                        if from_out == 0 || to_in == 0 {
                            return None;
                        }
                        let out_idx = (fi * 7 + ti * 3) % from_out;
                        let in_idx = (ti * 5 + fi * 11) % to_in;
                        Some(Connection::new(
                            NodeId(from_id),
                            out_idx as u32,
                            NodeId(to_id),
                            in_idx as u32,
                        ))
                    })
                    .collect();
                Just((base, cands))
            })
            .prop_map(|(mut base, cands)| {
                for c in cands {
                    base.connect(c);
                }
                base
            })
    }

    fn graphs_equal(a: &NodeGraph, b: &NodeGraph) -> bool {
        let mut ids_a: Vec<u64> = a.node_ids().map(|n| n.0).collect();
        let mut ids_b: Vec<u64> = b.node_ids().map(|n| n.0).collect();
        ids_a.sort_unstable();
        ids_b.sort_unstable();
        if ids_a != ids_b {
            return false;
        }
        for id in a.node_ids() {
            if a.node(id) != b.node(id) {
                return false;
            }
        }
        if a.connections().len() != b.connections().len() {
            return false;
        }
        let set_a: HashSet<Connection> = a.connections().iter().copied().collect();
        let set_b: HashSet<Connection> = b.connections().iter().copied().collect();
        set_a == set_b
    }

    proptest! {
        #![proptest_config(Config::with_cases(256))]

        #[test]
        fn graph_json_round_trip_preserves_structure(graph in arb_graph()) {
            let json = to_json(&graph).expect("serialize graph");
            let loaded = from_json(&json).expect("deserialize graph");
            prop_assert!(graphs_equal(&graph, &loaded), "structure must survive JSON round trip");

            // Byte-level idempotence: BTreeMap ordering makes re-serialization identical.
            let json2 = to_json(&loaded).expect("re-serialize graph");
            prop_assert_eq!(&json, &json2);
        }
    }

    #[test]
    fn schema_version_is_serialized_and_enforced() {
        let mut g = NodeGraph::new();
        g.add_node(NodeId(1), NodeDefinition::new("Solo", vec![], vec![]));
        let json = to_json(&g).unwrap();
        let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["schema_version"], SCHEMA_VERSION);

        for bad in [0u64, SCHEMA_VERSION as u64 + 1, 999_999] {
            v["schema_version"] = serde_json::json!(bad);
            assert!(
                from_json(&v.to_string()).is_err(),
                "version {bad} must be rejected"
            );
        }
        let mut no_version = serde_json::Value::Object(serde_json::Map::new());
        no_version["nodes"] = v["nodes"].clone();
        no_version["connections"] = v["connections"].clone();
        assert!(
            from_json(&no_version.to_string()).is_err(),
            "missing version must be rejected"
        );
    }
}

#[cfg(feature = "theme-tokens")]
mod theme_tokens_props {
    use mingot::theme::tokens::DesignTokens;
    use mingot::theme::{ColorSchemeMode, Theme, ThemeBuilder};
    use proptest::prelude::*;
    use proptest::test_runner::Config;

    fn arb_hex_color() -> impl Strategy<Value = String> {
        prop::array::uniform3(0u8..=255u8)
            .prop_map(|rgb| format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]))
    }

    fn arb_theme() -> impl Strategy<Value = Theme> {
        (
            arb_hex_color(),
            arb_hex_color(),
            0u32..24u32,
            0u32..24u32,
            any::<bool>(),
        )
            .prop_map(|(primary, surface, sp, rad, dark)| {
                let b = ThemeBuilder::from(Theme::default())
                    .primary_color(primary)
                    .color_scheme(if dark {
                        ColorSchemeMode::Dark
                    } else {
                        ColorSchemeMode::Light
                    })
                    .spacing_md(format!("{sp}px"))
                    .radius_md(format!("{rad}px"));
                // Also vary surface color via theme field if public:
                let mut t = b.build();
                t.colors.light.background = surface.clone();
                t.colors.dark.background = surface;
                t
            })
    }

    proptest! {
        #![proptest_config(Config::with_cases(256))]

        #[test]
        fn design_tokens_json_round_trip(theme in arb_theme()) {
            let tokens = DesignTokens::from_theme(&theme);
            let json = tokens.to_json().expect("serialize tokens");
            let recovered = DesignTokens::from_json(&json).expect("deserialize tokens");
            prop_assert_eq!(&tokens, &recovered);
            prop_assert_eq!(recovered.to_theme(), theme, "theme must survive tokens JSON round trip");
        }
    }
}
