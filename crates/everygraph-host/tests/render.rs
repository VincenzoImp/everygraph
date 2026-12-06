// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The one renderer of the command line and Python (`docs/ux-contract.md` H-0): every
//! kind of event, on both surfaces and in each rendering, keeps the rules of the
//! renderings (S-6 – S-9, W-1), and the two surfaces say the same error with the same
//! facts, each in its own form (M-1 – M-3).

use everygraph_host::message::{self, Call, Left, Problem, Shortfall, Way};
use everygraph_host::render::{Event, Input, Made, Surface, render};
use everygraph_host::text::Style;
use serde_json::json;

const STYLES: [Style; 4] = [
    // colour
    Style {
        unicode: true,
        colour: true,
        terminal: true,
        piped: false,
    },
    Style::PLAIN,
    // ascii
    Style {
        unicode: false,
        colour: false,
        terminal: true,
        piped: false,
    },
    Style::PIPED,
];

/// The messages of the catalogue, each as a document.
fn messages() -> Vec<message::Message> {
    let call = Call("g.pagerank()".to_owned());
    let shortfall = |machine, scratch_in_memory| Shortfall {
        subject: "pagerank",
        step: "per-node state",
        needs: 6_559_385_449,
        available: 1_000_000,
        budget: 6_000_000_000,
        machine,
        scratch_in_memory,
        held_elsewhere: Some((2_000_000_000, 8_000_000_000)),
        when: Some("checkpoint"),
    };
    let problem = Problem {
        line: 48_211_907,
        problem: "5 fields where the header has 7".to_owned(),
        column: None,
        excerpt: "0x4f3a,0x77e0,12.400".to_owned(),
    };
    let mut out = Vec::new();
    for surface in [Surface::Command, Surface::Python] {
        out.push(message::budget(
            surface,
            &shortfall(Some(61_000_000_000), true),
            &call,
        ));
        out.push(message::budget(
            surface,
            &shortfall(Some(1_000_000_000), false),
            &call,
        ));
    }
    out.extend([
        message::budget_above_machine(
            "--memory 80GB",
            80_000_000_000,
            61_000_000_000,
            16_000_000_000,
            8_000_000_000,
        ),
        message::output_exists("transfers.eg", true, &call),
        message::output_exists("out.csv", false, &Call::default()),
        message::corrupt("g.eg", "the table of contents is cut short", Some("toc")),
        message::invalid_rows("transfers.csv", &[problem], 1_204, 1_830_402_119),
        message::changed("transfers.csv"),
        message::invalid_keys("t.csv", &["0x1".to_owned()], 3, &call),
        message::column_clash("t.csv", "edges", &call),
    ]);
    out
}

/// The columns `line` takes on a terminal: its characters, less its colour instructions.
fn visible(line: &str) -> usize {
    let mut n = 0;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            chars.by_ref().find(|&c| c == 'm');
        } else {
            n += 1;
        }
    }
    n
}

#[test]
fn every_rendering_keeps_its_rules() {
    let input = Input {
        name: "transfers.csv".to_owned(),
        bytes: 38_200_000_000,
        rows: (1_830_402_118, false),
        ids: "text".to_owned(),
        direction: "undirected (the column names give no direction)",
        duplicates: "kept as events",
        self_loops: "dropped",
        columns: vec![("from".to_owned(), "source"), ("to".to_owned(), "target")],
        ignored: vec!["gas".to_owned(), "nonce".to_owned()],
    };
    let plan = json!({
        "operation": "pagerank",
        "graph": {"path": "/data/g.eg", "bytes": 9_300_000_000_u64, "nodes": 41_652_230, "edges": 1_468_365_182},
        "machine": {"cores": 16, "memory_bytes": 61_000_000_000_u64, "memory_free_bytes": 16_000_000_000_u64},
        "budget": {"memory_bytes": 20_000_000_000_u64, "memory_from": "argument", "above_free": true},
        "regime": {"name": "mapped", "reason": "the edges do not fit beside the state"},
        "estimate": {"peak_memory_bytes": {"value": 5_900_000_000_u64}, "scratch_bytes": {"value": 0},
                     "output_bytes": {"value": 330_000_000}},
        "scratch": {"free_bytes": 1_400_000_000_000_u64},
        "output": {"path": "/data/g.eg", "kind": "result"},
    });
    let stopped = json!({
        "reason": "interrupt", "during": "building", "fraction": 0.61,
        "kept": ["reading", "identifiers"],
        "scratch": {"path": ".everygraph-7c1e", "bytes": 31_000_000_000_u64},
        "partial": null, "discard": [".everygraph-7c1e"],
    });
    let made = Made {
        name: "transfers.eg".to_owned(),
        facts: vec!["9.3 GB".to_owned()],
        seconds: 3_700.0,
        dropped: vec!["4,201 self-loops".to_owned()],
        merged: 3,
        file: Some("transfers.eg".to_owned()),
    };
    let documents: Vec<_> = messages().iter().map(message::Message::document).collect();
    let ways = [Way::phrase("restore a copy of the file to get it back", "")];
    let mut events = vec![
        Event::Input(&input),
        Event::Plan {
            document: &plan,
            long: true,
        },
        Event::Phase {
            name: "identifiers",
            detail: "212,418,907 identifiers",
            seconds: Some(38.0),
        },
        Event::Phase {
            name: "reading",
            detail: "1,830,402,118 rows",
            seconds: None,
        },
        Event::Stopped {
            stopped: &stopped,
            written: "nothing: there is no transfers.eg yet",
        },
        Event::Warning {
            message: "The newest commit, generation 4, could not be read.",
            why: "The file reads as generation 3, which is whole. Generation 4 is damaged, \
                  or its commit was cut short.",
            ways: &ways,
            continuing: "Nothing was changed.",
        },
        Event::Made(&made),
    ];
    let left = Left::Written;
    events.extend(documents.iter().map(|document| Event::Error {
        document,
        left: &left,
    }));
    for surface in [Surface::Command, Surface::Python] {
        for style in STYLES {
            let text = render(&events, surface, style, 80);
            for line in text.lines() {
                assert!(visible(line) <= 80, "{surface:?} {style:?}: {line}");
            }
            if !style.colour {
                assert!(!text.contains('\u{1b}'), "{style:?}");
            }
            if !style.unicode && surface == Surface::Command {
                assert!(text.is_ascii(), "{style:?}: {text}");
            }
        }
    }
}

/// An error says the same facts on both surfaces: every way forward with its note, the
/// command line's form on the command line and the Python call in Python, and the same
/// last line.
#[test]
fn both_surfaces_say_each_error_with_the_same_ways() {
    for message in messages() {
        let document = message.document();
        for left in [
            Left::Written,
            Left::Changed,
            Left::Kept("Kept reading.".to_owned()),
        ] {
            let event = Event::Error {
                document: &document,
                left: &left,
            };
            let command = render(&[event], Surface::Command, Style::PLAIN, 80);
            let python = render(&[event], Surface::Python, Style::PLAIN, 80);
            assert_eq!(command.lines().last(), python.lines().last());
            for way in &message.ways {
                assert!(
                    command.contains(&format!("    {}", way.command)),
                    "{command}"
                );
                let form = if way.python.is_empty() {
                    &way.command
                } else {
                    &way.python
                };
                assert!(
                    python.contains(&format!("    {form}")) || way.python.is_empty(),
                    "{python}"
                );
                assert!(command.contains(&way.note) && python.contains(&way.note));
            }
            assert!(command.starts_with(&format!("✗ {}", message.headline)));
            assert!(python.starts_with(&message.headline[..message.headline.find(' ').unwrap()]));
        }
    }
}

#[test]
fn a_way_forward_adds_its_argument_to_the_call() {
    assert_eq!(
        Call("g.pagerank()".to_owned()).with("memory=\"6GB\""),
        "g.pagerank(memory=\"6GB\")"
    );
    assert_eq!(
        Call("eg.read('e.csv')".to_owned()).with("ids=\"string\""),
        "eg.read('e.csv', ids=\"string\")"
    );
    assert_eq!(Call::default().with("overwrite=True"), "");
}

/// The worked `OutputExists` document of `docs/ux-contract.md` (exit status 1), for a
/// call with no other argument (the example's `…`).
#[test]
fn an_output_in_the_way_says_what_the_contract_says() {
    let call = Call("eg.read(\"transfers.parquet\")".to_owned());
    let document = message::output_exists("transfers.eg", true, &call).document();
    assert_eq!(
        document,
        json!({
            "schema": 1,
            "error": "OutputExists",
            "message": "transfers.eg exists and holds another graph.",
            "path": "transfers.eg",
            "holds": "other graph",
            "ways_forward": [
                {
                    "command": "--out FILE",
                    "python": "eg.read(\"transfers.parquet\", out=\"FILE\")",
                    "note": "write the graph under another name"
                },
                {
                    "command": "--overwrite",
                    "python": "eg.read(\"transfers.parquet\", overwrite=True)",
                    "note": "replace the other graph"
                }
            ],
            "changed": false
        })
    );
}
