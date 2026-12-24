<p align="center">
  <a href="https://cyanea.bio/labs">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.png">
      <img alt="Cyanea Labs: Rust libraries for biology, from sequences to structures, in 18 crates" src=".github/assets/banner-light.png" width="100%">
    </picture>
  </a>
</p>

<p align="center">The open-source Rust libraries under Cyanea: sequences, alignment, omics, statistics and more, for native code, WebAssembly and Python.</p>

<p align="center">
  <a href="https://cyanea.bio">Website</a> &middot;
  <a href="https://docs.cyanea.bio">Docs</a> &middot;
  <a href="https://cyanea.bio/learn">Learn</a> &middot;
  <a href="https://github.com/cyanea-bio">All repositories</a>
</p>

<p align="center">
  <a href="https://github.com/cyanea-bio/labs/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/cyanea-bio/labs/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <a href="LICENSE"><img alt="Licence: Apache-2.0" src="https://img.shields.io/badge/licence-Apache--2.0-5B3FD9?style=flat-square"></a>
  <a href="rust-toolchain.toml"><img alt="Rust 1.100" src="https://img.shields.io/badge/rust-1.100-5B3FD9?style=flat-square&logo=rust&logoColor=white"></a>
</p>

<p align="center">
  <a href="docs/">Library docs</a> &middot;
  <a href="docs/ARCHITECTURE.md">Architecture</a> &middot;
  <a href="docs/BUILDING.md">Build guide</a> &middot;
  <a href="docs/BINDINGS.md">Bindings</a> &middot;
  <a href="docs/GUIDE.md">Usage guide</a> &middot;
  <a href="https://github.com/cyanea-bio/labs/issues">Issues</a>
</p>

---

Cyanea Labs is a Cargo workspace of 18 crates covering the core primitives of computational biology: sequence analysis, alignment, genomic intervals, statistics, machine learning, cheminformatics, structural biology, phylogenetics, metagenomics, epigenomics, proteomics, and network and pathway biology. Everything compiles to native code, WebAssembly and Python (via PyO3).

These are the libraries that do the computing inside [Cyanea](https://cyanea.bio), the system of record for computational biology. The [platform](https://github.com/cyanea-bio/cyanea) calls them on the server through an Elixir NIF bridge, and in the browser through WebAssembly, so the same code runs your notebook wherever it executes. You can also use them on their own in any pipeline.

3,700+ tests. `unsafe` only in the SIMD kernels, the GPU backends and memory mapping. No heavyweight C/C++ dependencies in the core path.

## Quickstart

```bash
# Check everything compiles
cargo check --workspace

# Run all tests (exclude cyanea-py unless Python env is configured)
cargo test --workspace --exclude cyanea-py

# Test a single crate
cargo test -p cyanea-seq

# Run benchmarks
cargo bench -p cyanea-align
```

### From Rust

```rust
use cyanea_align::{needleman_wunsch, ScoringMatrix, ScoringScheme};
use cyanea_seq::DnaSequence;
use cyanea_stats::descriptive::describe;

// Sequence analysis
let seq = DnaSequence::new(b"ATCGATCG").unwrap();
assert_eq!(seq.gc_content(), 0.5);

// Global alignment: match +2, mismatch -1, gap open -5, gap extend -2
let scoring = ScoringScheme::Simple(ScoringMatrix::new(2, -1, -5, -2).unwrap());
let result = needleman_wunsch(b"ACGTACGT", b"ACGTGCGT", &scoring).unwrap();
println!("{} {}", result.score, result.cigar_string()); // 13 4=1X3=

// Descriptive statistics
let stats = describe(&[1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
println!("mean={}, std={:.2}", stats.mean, stats.std_dev);
```

### From Python

```python
from cyanea import align, io, ml

# Align two sequences
result = align.align_dna(b"ACGTACGT", b"CGTAC", mode="local")
print(result.score, result.cigar_string)

# Parse a VCF file
variants = io.parse_vcf("variants.vcf")

# PCA of 3 samples with 3 features each
pca = ml.pca([0, 1, 2, 1, 0, 3, 2, 3, 0], n_features=3, n_components=2)
print(pca.explained_variance_ratio)
```

### From JavaScript / TypeScript

```typescript
// Build the package from this repository first (see "WebAssembly" below).
import init from "@cyanea/bio/pkg";
import { Align, Seq, Stats } from "@cyanea/bio";

await init();
const result = Align.alignDnaCustom("ACGTACGT", "CGTAC", "local", 2, -1, -5, -2);
const gc = Seq.gcContent("ATCGATCG"); // 50 (percent)
const desc = Stats.describe([1, 2, 3, 4, 5]);
```

## Crates

| Crate | What it does | Tests |
|-------|-------------|------:|
| **[cyanea-core](cyanea-core/)** | Error types, traits, SHA-256, zstd/gzip, mmap, log-space probability, rank/select bitvectors, wavelet matrix, Fenwick tree | 58 |
| **[cyanea-seq](cyanea-seq/)** | DNA/RNA/protein sequences, FASTA/FASTQ, k-mers, 2-bit encoding, suffix array, FM-index, BWT, FMD-index, MinHash, pattern matching (KMP, Boyer-Moore, Myers bit-parallel), PSSM/motif scanning, ORF finder, codon tables, sequence masking, RNA secondary structure, protein properties, read simulation, de Bruijn graphs, assembly QC, long-read analysis (PacBio/Nanopore), structural variant calling, nanopore QC/methylation | 515 |
| **[cyanea-align](cyanea-align/)** | Needleman-Wunsch, Smith-Waterman, semi-global, banded, MSA, seed-and-extend, minimizers, WFA, POA, LCSk++, pair HMM, profile HMM, X-drop/Z-drop, spliced alignment, CIGAR utilities, substitution matrices (BLOSUM/PAM), SIMD (NEON/SSE4.1/AVX2), GPU dispatch | 324 |
| **[cyanea-omics](cyanea-omics/)** | Genomic coordinates, interval sets/trees, genome arithmetic, expression matrices, sparse matrices, variants, gene annotations, coordinate liftover, AnnData/h5ad/zarr, variant annotation/VEP, CNV/CBS, methylation, spatial transcriptomics (Visium/MERFISH/Slide-seq, cell segmentation, spatial domains, SVG detection, cell-cell communication, deconvolution), single-cell (HVG, normalize, Leiden/Louvain, diffusion map, DPT, PAGA, markers, Harmony/ComBat/MNN, MTX/CSC, RNA velocity, batch correction metrics), clinical genomics (ACMG/AMP classification, ClinVar matching, pharmacogenomics, HLA typing, TMB, MSI), microarray analysis (RMA normalization, limma-style differential expression, Illumina methylation array analysis), Hi-C contact matrices, TAD calling, A/B compartments, loop detection, CRISPR (guide RNA scoring, off-target prediction, MAGeCK-style screen analysis, base editing CBE/ABE) | 603 |
| **[cyanea-io](cyanea-io/)** | CSV, VCF, BED, BEDPE, GFF3, GTF, SAM, BAM, CRAM, BCF, Parquet, BLAST, BLAST XML, MAF, GenBank, bigWig, Stockholm, Clustal, Phylip, EMBL, PIR, ABI, bedGraph, GFA, CEL/GPR/IDAT microarray formats, FCS (Flow Cytometry Standard 2.0/3.0/3.1), indexed BAM/VCF, BAM ops, VCF ops, variant calling, fetch clients | 381 |
| **[cyanea-stats](cyanea-stats/)** | Descriptive stats, correlation, hypothesis tests (t, chi-squared, Mann-Whitney, Fisher, KS), distributions, PCA, effect sizes, Bayesian conjugate priors, combinatorics, population genetics (Fst, Tajima's D, LD), differential expression, enrichment (GSEA, ORA), ordination (PCoA, NMDS), multivariate tests (PERMANOVA, ANOSIM), survival analysis, ecological diversity | 385 |
| **[cyanea-ml](cyanea-ml/)** | K-means, DBSCAN, hierarchical clustering, pairwise distances, KNN, PCA, t-SNE, UMAP, random forest, GBDT, feature selection, HMM, classification metrics, cross-validation | 269 |
| **[cyanea-chem](cyanea-chem/)** | SMILES/SDF V2000/V3000, SMARTS, molecular fingerprints (Morgan, MACCS), substructure search, stereochemistry, canonical SMILES, 200+ descriptors, drug-likeness (Lipinski, QED, PAINS), scaffolds (Murcko, MCS), 3D conformers (ETKDG), force fields (UFF, MMFF94), Gasteiger charges, chemical reactions (SMIRKS), standardization, metabolomics (mass matching, isotope patterns, RT prediction, KEGG pathway enrichment) | 223 |
| **[cyanea-struct](cyanea-struct/)** | PDB/mmCIF parsing, 3D geometry, DSSP secondary structure, Kabsch superposition, contact maps, Ramachandran analysis | 76 |
| **[cyanea-phylo](cyanea-phylo/)** | Newick/NEXUS parsing, distance matrices, UPGMA/NJ, Fitch/Sankoff parsimony, ML likelihood (GTR+G), bootstrap, tree search (NNI/SPR/TBR), model selection (AIC/BIC), protein models (LG/WAG/JTT), Bayesian MCMC, species tree (ASTRAL), UniFrac, simulation, consensus, dating, drawing | 225 |
| **[cyanea-meta](cyanea-meta/)** | Metagenomics: taxonomy (k-mer LCA classification), taxonomic profiling, alpha/beta diversity, compositional analysis (CLR/ILR, ALDEx2, ANCOM), functional annotation, metagenomic binning (TNF + coverage), assembly QC (N50/auN) | 117 |
| **[cyanea-epi](cyanea-epi/)** | Epigenomics: MACS2-style peak calling (narrow + broad), signal pileup/normalization, motif discovery/PWM scanning/MEME I/O, ChromHMM-like chromatin state learning, differential binding (DESeq2-style), nucleosome positioning, ATAC-seq QC (TSS enrichment, FRiP) | 75 |
| **[cyanea-proteomics](cyanea-proteomics/)** | Proteomics: MGF/mzML parsing, in-silico digestion (trypsin/LysC/chymotrypsin), fragment ions (b/y/a), database search (XCorr/hyperscore), protein inference (parsimony), label-free & TMT quantification, target-decoy FDR, mzTab output | 86 |
| **[cyanea-network](cyanea-network/)** | Network/pathway biology: graph types, centrality, community detection (Louvain/LP), PPI analysis, GRN inference (correlation/MI/CLR), pathway topology scoring, crosstalk, GMT/GraphML/SIF/GEXF I/O | 87 |
| **[cyanea-gpu](cyanea-gpu/)** | Backend trait with CPU, CUDA, Metal, and WebGPU implementations, GPU buffer management, k-mer counting, Smith-Waterman, MinHash, benchmarks | 86 |
| **[cyanea-datasets](cyanea-datasets/)** | Bundled sample datasets and structured protocol templates (10 wet lab + 6 dry lab): genomics, alignment, epigenomics, single-cell, chemistry, phylogenetics, metagenomics, structural biology | 56 |
| **[cyanea-wasm](cyanea-wasm/)** | WebAssembly bindings via wasm-bindgen (seq, io, align, stats, ml, chem, struct_bio, phylo, omics, core) | 226 |
| **[cyanea-py](cyanea-py/)** | Python bindings via PyO3 (seq, align, stats, ml, chem, struct_bio, phylo, io, omics, sc) with optional NumPy support | &mdash; |

## Architecture

> See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the full architecture guide with ASCII diagrams, feature flag details, data flow pipelines, and platform support matrix.

```
cyanea-core (foundation)
├── cyanea-seq          Sequences, indexing, k-mers
├── cyanea-align        Pairwise & multiple alignment
├── cyanea-omics        Genomic intervals, matrices, variants, spatial biology, single-cell, clinical genomics, CRISPR
├── cyanea-io           File format I/O
├── cyanea-stats        Statistics & distributions
├── cyanea-ml           Machine learning & clustering
├── cyanea-chem         Chemical structure, fingerprints & metabolomics
├── cyanea-struct       Protein structure & geometry
├── cyanea-phylo        Phylogenetics (optional: cyanea-ml)
├── cyanea-meta         Metagenomics & microbiome analysis
├── cyanea-epi          Epigenomics (ChIP-seq, ATAC-seq)
├── cyanea-proteomics   Proteomics & mass spectrometry
├── cyanea-network      Network/pathway biology
├── cyanea-gpu          GPU compute backends
├── cyanea-datasets     Bundled sample datasets
├── cyanea-wasm         → WebAssembly (package @cyanea/bio)
└── cyanea-py           → Python (PyO3 + maturin)
```

Most domain crates depend only on `cyanea-core`. `cyanea-epi` also uses `cyanea-stats`. Optional features add a few more links: `cyanea-io` can use `cyanea-omics` and `cyanea-stats`, `cyanea-omics` can use `cyanea-stats` and `cyanea-ml`, and `cyanea-phylo` can use `cyanea-ml`. The binding crates (`wasm`, `py`) aggregate the domain crates to expose a unified API. The Elixir NIF bridge lives in a [separate repo](https://github.com/cyanea-bio/cyanea) and depends on these crates via path.

## Feature Flags

All domain crates default to `std`. Opt into additional capabilities:

| Flag | Scope | What it enables |
|------|-------|-----------------|
| `parallel` | align, ml, stats, chem, struct, phylo, io | Rayon parallelism |
| `simd` | align | SIMD-accelerated alignment |
| `cuda` | gpu, align | CUDA GPU backend (requires CUDA toolkit) |
| `metal` | gpu, align | Metal GPU backend (macOS) |
| `wgpu` | gpu | WebGPU backend (cross-platform) |
| `blas` | ml, stats | BLAS-backed PCA |
| `wfa` | align | Wavefront alignment |
| `minhash` | seq | MinHash / FracMinHash sketching |
| `sam` | io | SAM format support |
| `bam` | io | BAM format (implies `sam`) |
| `cram` | io | CRAM format (implies `sam`) |
| `fcs` | io | FCS flow cytometry format (2.0/3.0/3.1) |
| `parquet` | io | Apache Parquet columnar format |
| `h5ad` | omics | HDF5-backed AnnData I/O |
| `zarr` | omics | Zarr v3 I/O |
| `single-cell` | omics | Single-cell analysis pipeline (Leiden, HVG, pseudotime, integration) |
| `serde` | all | Serialization support |
| `wasm` | wasm | wasm-bindgen annotations |
| `numpy` | py | NumPy array interop |

## Building Bindings

> See [`docs/BUILDING.md`](docs/BUILDING.md) for the complete build guide covering all targets, feature combinations, and troubleshooting.

### WebAssembly

```bash
cargo check -p cyanea-wasm --features wasm
cd cyanea-wasm && npm install && npm run build   # needs wasm-pack
```

This builds the `@cyanea/bio` package, which is not on npm yet. TypeScript types and a Web Worker API are included in `cyanea-wasm/ts/`.

### Python

```bash
PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 cargo check -p cyanea-py
cd cyanea-py && PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 maturin develop --release
```

### Elixir NIF

```bash
cargo check -p cyanea-native   # Check only (linking requires BEAM)
cd ../cyanea && mix compile     # Full build via Rustler
```

## Cross-Crate Pipelines

> See [`docs/GUIDE.md`](docs/GUIDE.md) for complete cross-crate workflow examples: FASTQ→alignment→variants, single-cell analysis, cheminformatics, phylogenetics, population genetics, and microbiome analysis.

## Contributing

```bash
# Full CI check
cargo fmt --all -- --check
cargo clippy --workspace --exclude cyanea-py
cargo test --workspace --exclude cyanea-py
```

**Using Claude Code?** See [`CLAUDE.md`](CLAUDE.md) for project context, architecture, and coding conventions.

## Licence

Apache-2.0. See [LICENSE](LICENSE).

---

<p align="center">
  <sub>Part of <a href="https://cyanea.bio">Cyanea</a>, the system of record for computational biology. Named for <i>Cyanea capillata</i>, the lion's mane jellyfish: long reach, lots of threads.</sub>
</p>
