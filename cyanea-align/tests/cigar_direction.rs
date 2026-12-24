//! Every aligner must write CIGAR operations in the SAM direction: `I` for
//! bases only in the query (gap in the target), `D` for bases only in the
//! target (gap in the query).

use cyanea_align::cigar::{alignment_to_cigar, cigar_string, query_consumed, reference_consumed};
use cyanea_align::simd::{banded_nw, banded_semi_global, banded_sw};
use cyanea_align::{
    needleman_wunsch, seed_extend_align, semi_global, smith_waterman, wfa_align, AlignmentResult,
    ScoringMatrix, ScoringScheme,
};

/// Two flanks long enough that opening a gap beats ending the alignment.
const LEFT: &[u8] = b"ACGTTGCAAGCTTAGC";
const RIGHT: &[u8] = b"CTAGGATCCATGCAAC";

/// `(with, without)`: the same sequence with and without `GGG` in the middle.
fn pair() -> (Vec<u8>, Vec<u8>) {
    ([LEFT, b"GGG", RIGHT].concat(), [LEFT, RIGHT].concat())
}

type Aligner = fn(&[u8], &[u8], &ScoringScheme) -> cyanea_core::Result<AlignmentResult>;

const ALIGNERS: &[(&str, Aligner)] = &[
    ("needleman_wunsch", needleman_wunsch),
    ("smith_waterman", smith_waterman),
    ("semi_global", semi_global),
    ("banded_nw", |q, t, s| banded_nw(q, t, s, 10)),
    ("banded_sw", |q, t, s| banded_sw(q, t, s, 10)),
    ("banded_semi_global", |q, t, s| {
        banded_semi_global(q, t, s, 10)
    }),
    ("wfa_align", wfa_align),
    ("seed_extend_align", |q, t, s| {
        seed_extend_align(q, t, s, 5, 3, 10)
    }),
];

fn check(name: &str, query: &[u8], target: &[u8], result: &AlignmentResult, gap: char) {
    let cigar = result.cigar_string();
    assert!(
        cigar.contains(&format!("3{gap}")),
        "{name}: expected 3{gap} in {cigar}"
    );
    // The CIGAR agrees with the gapped sequences...
    let expected = alignment_to_cigar(&result.aligned_query, &result.aligned_target).unwrap();
    assert_eq!(cigar, cigar_string(&expected), "{name}");
    // ...and with the coordinates.
    assert_eq!(
        query_consumed(&result.cigar),
        result.query_end - result.query_start,
        "{name}: query bases"
    );
    assert_eq!(
        reference_consumed(&result.cigar),
        result.target_end - result.target_start,
        "{name}: target bases"
    );
    assert!(result.query_end <= query.len() && result.target_end <= target.len());
}

#[test]
fn extra_query_bases_are_an_insertion() {
    let (with, without) = pair();
    let scoring = ScoringScheme::Simple(ScoringMatrix::dna_default());
    for (name, align) in ALIGNERS {
        let result = align(&with, &without, &scoring).unwrap();
        check(name, &with, &without, &result, 'I');
    }
}

#[test]
fn extra_target_bases_are_a_deletion() {
    let (with, without) = pair();
    let scoring = ScoringScheme::Simple(ScoringMatrix::dna_default());
    for (name, align) in ALIGNERS {
        let result = align(&without, &with, &scoring).unwrap();
        check(name, &without, &with, &result, 'D');
    }
}
