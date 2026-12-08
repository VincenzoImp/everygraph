use super::*;

/// Directed graphs read their in-lists and their projection, small enough for a debug
/// build: every choice gives the in-memory bits, and the bounds hold.
#[test]
fn every_choice_gives_the_bits_of_the_in_memory_run_on_directed_graphs() {
    for (n, m, seed) in [(40, 120, 1), (300, 900, 2), (1, 0, 3)] {
        let s = directed(n.max(2), m, seed);
        assert!(check(&format!("directed {n}"), &s) > 0);
        // The same file without its in-adjacency: what a call needs is built, and gives
        // the bits of the file that holds it within the plan's peak.
        let mut bare = directed(n.max(2), m, seed);
        bare.inn = None;
        assert!(check_against(&format!("directed {n}, no in-lists"), &bare, &s) > 0);
    }
}

/// The oracle's CI corpus ([`corpus`]), each graph as stored and, when directed, without
/// its in-adjacency: every choice gives the in-memory bits, and the bounds hold. Every
/// fourth graph at `pr`; each at `nightly`; and the graph of 2^21 sparse identifiers too
/// at `release`.
#[test]
fn every_choice_gives_the_bits_of_the_in_memory_run_on_the_corpus() {
    let mut checked = 0;
    let step = tier().pick(4, 1, 1);
    for graph in corpus(step, tier() == TestTier::Release) {
        let p = Projection::new(&graph);
        let s = Stored::of(&p);
        checked += check(&graph.name, &s);
        if s.directed {
            // The same file without its in-adjacency: what a call needs is built.
            let mut bare = Stored::of(&p);
            bare.inn = None;
            let name = format!("{}, no in-lists", graph.name);
            checked += check_against(&name, &bare, &s);
        }
    }
    // More than 1,000 choices on the whole corpus.
    assert!(checked > 1000 / step, "{checked}");
}

/// A star (one hub of degree 20,000, so k-core samples it and readers grow), a star of
/// 18,000 that k-core does not sample (its list is cut into parts and copied out), and a
/// path: the extremes of the frontier and reader bounds, small enough for a debug build.
#[test]
fn every_choice_gives_the_bits_of_the_in_memory_run_on_a_star_and_a_path() {
    let stars = [("star", star(20_001)), ("star of parts", star(18_001))];
    for (name, s) in stars.into_iter().chain([("path", path(20_001))]) {
        assert!(check(name, &s) > 0);
    }
}

/// `PageRank` that counts the edges of a pair reads the `.events` of both lists: every
/// choice gives the bits of the in-memory run with the counts as weights, within the
/// plan's peak.
#[test]
fn counted_edges_give_the_bits_of_the_in_memory_run() {
    for directed in [true, false] {
        let s = Stored::with_counts(&multigraph(200, 700, 5, directed), directed);
        assert!(s.events[0].is_some() && s.events[1].is_some() == directed);
        let edges = call("pagerank", vec![("weight", Arg::Choice("edges"))]);
        let pairs = bits(&s.in_memory(&pagerank("full")).unwrap());
        assert_ne!(
            bits(&s.in_memory(&edges).unwrap()),
            pairs,
            "the counts change the ranks"
        );
        assert!(check(&format!("counted, directed {directed}"), &s) > 0);
    }
}
