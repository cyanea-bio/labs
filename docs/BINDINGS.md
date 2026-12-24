# Bindings Guide

Cyanea provides bindings for three non-Rust targets: Python (via PyO3), WebAssembly (via wasm-bindgen), and Elixir NIFs (via Rustler). All bindings wrap the same Rust domain crates, so behavior is identical across targets.

## Python Bindings (`cyanea-py`)

The Python package exposes 11 submodules. Install with maturin:

```bash
cd cyanea-py
PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 maturin develop --release
```

The [API reference](../cyanea-py/docs/API.md) lists every class and function. The [usage guide](../cyanea-py/docs/GUIDE.md) has longer examples.

### `cyanea.seq`

Sequence types, FASTA and FASTQ files, pattern search, ORFs, RNA folding, read simulation.

```python
from cyanea import seq

dna = seq.DnaSequence(b"ATCGATCG")
print(dna.gc_content())          # 0.5
print(dna.reverse_complement())  # CGATCGAT
kmers = dna.kmers(4)
hits = seq.kmp(b"ACGTACGT", b"GTA")
```

### `cyanea.align`

Pairwise and multiple sequence alignment, and CIGAR tools. Sequences are `bytes`.

```python
from cyanea import align

result = align.align_dna(b"ACGTACGT", b"ACGACGT", mode="global")
print(result.score, result.cigar_string)

msa = align.progressive_msa([b"ACGT", b"ACGGT", b"ACT"])
```

### `cyanea.stats`

Descriptive statistics, hypothesis tests, effect sizes, survival analysis, enrichment, diversity, population genetics.

```python
from cyanea import stats

summary = stats.describe([1.0, 2.0, 3.0, 4.0])
print(summary.mean, summary.std_dev)

result = stats.t_test_two_sample([1.0, 2.0, 3.0], [4.0, 5.0, 6.0])
print(result.statistic, result.p_value)
```

### `cyanea.core`

Hashing and compression.

```python
from cyanea import core

digest = core.sha256(b"ACGT")
compressed = core.zstd_compress(b"ACGTACGTACGT")
original = core.zstd_decompress(compressed)
```

### `cyanea.ml`

Clustering, embeddings, trees, nearest neighbors, metrics. Matrices are flat, row-major lists.

```python
from cyanea import ml

data = [0.0, 0.0, 0.1, 0.2, 5.0, 5.0, 5.1, 5.2]  # 4 samples, 2 features
clusters = ml.kmeans(data, n_features=2, n_clusters=2)
embedding = ml.pca(data, n_features=2, n_components=1).transformed
distances = ml.pairwise_distances(data, n_features=2, metric="euclidean")
```

### `cyanea.chem`

Molecules, fingerprints, properties, conformers, force fields, reactions.

```python
from cyanea import chem

mol = chem.parse_smiles("CCO")
props = chem.molecular_properties("CCO")
print(props.molecular_weight, props.hbd)

similarity = chem.tanimoto("CCO", "CCCO", radius=2, n_bits=2048)
```

### `cyanea.struct_bio`

PDB and mmCIF structures.

```python
from cyanea import struct_bio

with open("structure.pdb") as f:
    structure = struct_bio.parse_pdb(f.read())
assignments = structure.secondary_structure()
contacts = struct_bio.contact_map(structure, chain_index=0, cutoff=8.0)
```

### `cyanea.phylo`

Phylogenetic trees: parsing, construction, comparison, simulation.

```python
from cyanea import phylo

tree = phylo.parse_newick("((A:0.1,B:0.2):0.3,C:0.4);")
nj_tree = phylo.neighbor_joining(["A", "B", "C"], [[0, 1, 2], [1, 0, 1.5], [2, 1.5, 0]])
print(tree.robinson_foulds(nj_tree))
```

### `cyanea.io`

File format parsing. The functions take a path, except for BLAST XML, bedGraph and GFA, which take text.

```python
from cyanea import io

variants = io.parse_vcf("variants.vcf")
regions = io.parse_bed("regions.bed")
genes = io.parse_gff3("annotations.gff3")
records = io.parse_sam("alignments.sam")
```

### `cyanea.omics`

Interval operations, liftover, variant annotation, methylation, spatial statistics.

```python
from cyanea import omics

Interval = omics.PyGenomicInterval
a = [Interval("chr1", 100, 200), Interval("chr1", 150, 300)]
b = [Interval("chr1", 180, 400)]

merged = omics.merge_intervals(a)
shared = omics.intersect_intervals(a, b)
```

### `cyanea.sc`

Single-cell analysis. Start from a flat, row-major matrix of cells by genes.

```python
from cyanea import sc

counts = [9, 1, 0, 8, 2, 0, 9, 0, 1, 0, 1, 9, 1, 0, 8, 0, 2, 9]  # 6 cells, 3 genes
normalized = sc.normalize_total(counts, n_features=3)
graph = sc.neighbors(normalized, n_features=3, n_neighbors=2)
clusters = sc.leiden(graph.distances, graph.connectivities, n_obs=6)
markers = sc.rank_genes_groups(normalized, 3, [str(c) for c in clusters.labels])
```

## WASM/TypeScript Bindings (`cyanea-wasm`)

The package is named `@cyanea/bio` and is built from source; it is not on npm yet. The WASM package wraps 10 domain modules with a JSON-based API.

### Build

```bash
cd cyanea-wasm
npm install
npm run build   # needs wasm-pack
npm test
```

### Modules

| Namespace | Domain |
|-----------|--------|
| `Seq` | Sequences, FASTA/FASTQ, k-mers, FM-index |
| `Align` | Pairwise and multiple alignment |
| `Stats` | Statistical tests, distributions |
| `ML` | Clustering, PCA, t-SNE, UMAP |
| `Chem` | SMILES, fingerprints, properties |
| `StructBio` | PDB/mmCIF, DSSP, Kabsch |
| `Phylo` | Newick trees, NJ, bootstrap |
| `IO` | VCF, BED, GFF3, SAM parsing |
| `Omics` | Intervals, variants, annotation |
| `Core` | SHA-256, compression |

### JSON Envelope

The raw WASM functions return JSON strings with a consistent envelope. The TypeScript wrapper unpacks it:

```json
{"ok": <value>}
{"error": "<message>"}
```

Helper functions in the Rust source:
- `wasm_ok(val)` -- serialize success to `{"ok": val}`
- `wasm_err(msg)` -- serialize error to `{"error": msg}`
- `wasm_result(r)` -- convert `Result<T, E>` to the appropriate envelope

### Usage

```javascript
import init from '@cyanea/bio/pkg';
import { Phylo, Align, Stats } from '@cyanea/bio';

await init();

const tree = Phylo.newickInfo('((A:0.1,B:0.2):0.3,C:0.4);');
const alignment = Align.alignDna('ACGT', 'ACGTT', 'local');
const stats = Stats.describe([1.0, 2.0, 3.0, 4.0]);
```

### TypeScript Types

TypeScript type definitions are in `cyanea-wasm/ts/types.ts`. The wrapper in `cyanea-wasm/ts/index.ts` provides typed functions that parse the JSON envelope and return native objects.

## Elixir NIF Bindings

The NIF crate lives in `../cyanea/native/cyanea_native/` and depends on Cyanea Labs crates via path dependencies.

### Build

```bash
cd ../cyanea
mix compile
```

### Check (Rust only, without BEAM)

```bash
cargo check -p cyanea-native
```

### Elixir Modules

The NIF bindings expose domain functionality through Elixir modules:

- `Cyanea.Seq` -- Sequence types and operations
- `Cyanea.Align` -- Pairwise alignment
- `Cyanea.Stats` -- Statistical functions
- `Cyanea.ML` -- Machine learning
- `Cyanea.Chem` -- Cheminformatics
- `Cyanea.Struct` -- Structural biology
- `Cyanea.Phylo` -- Phylogenetics
- `Cyanea.IO` -- File format parsing

### Usage

```elixir
{:ok, tree} = Cyanea.Phylo.parse_newick("((A:0.1,B:0.2):0.3,C:0.4);")
{:ok, result} = Cyanea.Align.align_dna("ACGT", "ACGTT", :local)
{:ok, stats} = Cyanea.Stats.describe([1.0, 2.0, 3.0, 4.0])
```

## Error Mapping

All bindings convert `CyaneaError` from Rust into target-appropriate error types:

| Rust (`CyaneaError`) | Python Exception | WASM JSON | Elixir |
|-----------------------|-----------------|-----------|--------|
| `Io(io::Error)` | `IOError` | `{"error": "..."}` | `{:error, msg}` |
| `Parse(String)` | `ValueError` | `{"error": "..."}` | `{:error, msg}` |
| `InvalidInput(String)` | `ValueError` | `{"error": "..."}` | `{:error, msg}` |
| `Compression(String)` | `RuntimeError` | `{"error": "..."}` | `{:error, msg}` |
| `Hash(String)` | `RuntimeError` | `{"error": "..."}` | `{:error, msg}` |
| `Other(String)` | `RuntimeError` | `{"error": "..."}` | `{:error, msg}` |

### Python error handling

The `IntoPyResult` trait (defined in `cyanea-py`) converts `Result<T, CyaneaError>` into `PyResult<T>`:

```python
try:
    result = align.align_dna(b"ACGT", b"ACGT", mode="diagonal")
except ValueError as e:
    print(f"Invalid input: {e}")
except IOError as e:
    print(f"I/O error: {e}")
```

### WASM error handling

The TypeScript wrapper throws a `CyaneaError`. The raw functions return the envelope, so check it:

```javascript
import { align_dna } from '@cyanea/bio/pkg';

const result = JSON.parse(align_dna('ACGT', 'ACGT', 'diagonal'));
if (result.error) {
    console.error(result.error);
} else {
    console.log(result.ok);
}
```

## NumPy Interop

With the `numpy` feature, some ML functions have a variant that returns a 2-D NumPy array:

```bash
PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 maturin develop --release --features numpy
```

```python
import numpy as np
from cyanea import ml

data = np.random.default_rng(42).normal(size=(50, 10)).ravel()  # flat, row by row

embedding = ml.pca_np(data, n_features=10, n_components=2)    # shape (50, 2)
distances = ml.pairwise_distances_np(data, n_features=10)     # shape (50, 50)
umap_out = ml.umap_np(data, n_features=10, n_components=2)    # shape (50, 2)
tsne_out = ml.tsne_np(data, n_features=10, n_components=2, perplexity=10.0)
```

The names of these variants end in `_np`. They take a flat, row-major array or list. All other functions return Python lists.
