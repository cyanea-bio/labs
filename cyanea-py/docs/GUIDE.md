# cyanea-py Usage Guide

## Installation

```bash
# From source (recommended during development)
pip install maturin
cd cyanea-py
PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 maturin develop --release

# With NumPy support
PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 maturin develop --release --features numpy
```

## Quick Start

Functions that take a sequence for alignment expect `bytes`. Most other functions take `str`. Matrices are flat, row-major lists with an `n_features` argument.

```python
from cyanea import seq, align, stats

# Sequence analysis
dna = seq.DnaSequence(b"ATCGATCG")
print(f"GC: {dna.gc_content():.1%}")       # 50.0%
print(f"RevComp: {dna.reverse_complement()}")

# Alignment
result = align.align_dna(b"ACGT", b"ACGTT", mode="local")
print(f"Score: {result.score}, CIGAR: {result.cigar_string}")

# Statistics
summary = stats.describe([1.0, 2.0, 3.0, 4.0, 5.0])
print(f"Mean: {summary.mean}, Std: {summary.std_dev:.2f}")
```

## Sequence Analysis

```python
from cyanea import seq

# DNA manipulation
dna = seq.DnaSequence(b"ATCGATCGATCG")
rna = dna.transcribe()          # RnaSequence
protein = dna.translate()       # ProteinSequence
kmers = dna.kmers(3)            # List of 3-mers

# File parsing
fasta = seq.fasta_stats("sequences.fa")
print(f"Sequences: {fasta.sequence_count}, Total bases: {fasta.total_bases}")

records = seq.parse_fastq("reads.fq")
print(f"Read count: {len(records)}")

# RNA folding
fold = seq.rna_nussinov("GCGCAAUAGCGC")
print(f"Structure: {fold.structure}, Pairs: {fold.max_pairs}")

# Protein properties
props = seq.protein_properties("MKWVTFISLLLLFSSAYS")
print(f"pI: {props.isoelectric_point:.1f}, GRAVY: {props.gravy:.2f}")
```

## Alignment

```python
from cyanea import align

# Local alignment
result = align.align_dna(b"ACGTACGT", b"CGTAC", mode="local", match_score=2, mismatch_score=-1)
print(f"Score: {result.score}, Identity: {result.identity:.1%}")

# Protein alignment with a named matrix
result = align.align_protein(b"MKWVT", b"MKWIT", mode="global", matrix="blosum62")

# Batch alignment
results = align.align_batch([(b"ACGT", b"ACGTT"), (b"GGCC", b"GGGCC")], mode="local")
```

## Statistics

```python
from cyanea import stats

# Hypothesis testing
t = stats.t_test_two_sample([1, 2, 3, 4, 5], [3, 4, 5, 6, 7])
print(f"T={t.statistic:.2f}, p={t.p_value:.4f}")

# Correlation
r = stats.pearson([1, 2, 3, 4, 5], [2, 4, 6, 8, 10])
print(f"Pearson r: {r}")

# Survival analysis: times, and whether the event was observed
km = stats.kaplan_meier([1, 2, 3, 5, 7, 10], [True, True, False, True, False, True])
print(f"Median survival: {km.median_survival}")

# Enrichment: a ranked gene list and named gene sets
ranked = [("BRCA1", 2.5), ("TP53", 1.8), ("EGFR", 0.4), ("MYC", -0.9), ("KRAS", -1.7)]
for gene_set in stats.gsea_preranked(ranked, {"repair": ["BRCA1", "TP53"]}, 100):
    print(gene_set.name, gene_set.es, gene_set.p_value)
```

## Machine Learning

```python
from cyanea import ml

# 6 samples with 2 features each, row by row
data = [0.0, 0.0, 0.1, 0.2, 0.2, 0.1, 5.0, 5.0, 5.1, 5.2, 5.2, 5.1]
labels = [0, 0, 0, 1, 1, 1]

# Dimensionality reduction
pca = ml.pca(data, n_features=2, n_components=1)
print(f"Explained variance: {pca.explained_variance_ratio}")
umap = ml.umap(data, n_features=2, n_components=2, n_neighbors=3)

# Clustering
km = ml.kmeans(data, n_features=2, n_clusters=2)
print(f"Labels: {km.labels}, Inertia: {km.inertia:.2f}")

# Classification
forest = ml.RandomForest(data, 2, labels, n_trees=10)
predicted = forest.predict_batch(data, 2)
cm = ml.confusion_matrix(labels, predicted)
print(f"Accuracy: {cm.accuracy}")
auc = ml.roc_auc([0.1, 0.4, 0.35, 0.8], [False, False, True, True])
```

## NumPy Integration

Build with the `numpy` feature. The `_np` variants read a flat NumPy array and return a 2-D array.

```python
import numpy as np
from cyanea import ml

data = np.random.default_rng(42).normal(size=(50, 10)).ravel()

coords = ml.pca_np(data, n_features=10, n_components=2)      # shape (50, 2)
distances = ml.pairwise_distances_np(data, n_features=10)    # shape (50, 50)
embedding = ml.umap_np(data, n_features=10, n_components=2)  # shape (50, 2)
```

## Chemistry

```python
from cyanea import chem

mol = chem.parse_smiles("c1ccccc1O")
print(f"Formula: {mol.molecular_formula()}")
print(f"MW: {mol.molecular_weight():.1f}")
print(f"Canonical: {mol.canonical_smiles()}")

fp = mol.morgan_fingerprint(radius=2, n_bits=2048)
print(f"Bits set: {len(fp)}")

sim = chem.tanimoto("c1ccccc1", "c1ccccc1O")
print(f"Tanimoto: {sim:.3f}")
```

## Structural Biology

```python
from cyanea import struct_bio

with open("structure.pdb") as f:
    structure = struct_bio.parse_pdb(f.read())
print(f"Chains: {structure.chain_count()}, Residues: {structure.residue_count()}")

for assignment in structure.secondary_structure():
    print(f"{assignment.residue_num} {assignment.residue_name}: {assignment.structure}")

contacts = struct_bio.contact_map(structure, chain_index=0, cutoff=8.0)

moving = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)]
target = [(5.0, 0.0, 0.0), (6.0, 0.0, 0.0), (5.0, 1.0, 0.0)]
print(struct_bio.rmsd(moving, target))   # 5.0
aligned = struct_bio.kabsch_align(moving, target)
```

## Phylogenetics

```python
from cyanea import phylo

tree = phylo.parse_newick("((A:0.1,B:0.2):0.3,C:0.4);")
print(f"Leaves: {tree.leaf_names()}")

dist = phylo.evolutionary_distance("ACGTACGT", "ACGTGCGT", model="jc")
nj_tree = phylo.neighbor_joining(["A", "B", "C"], [[0, 1, 2], [1, 0, 1.5], [2, 1.5, 0]])
print(nj_tree.to_newick())

# Simulation
coalescent = phylo.simulate_coalescent(10, 1000, seed=42)
sequences = phylo.simulate_evolution(tree, 100, model="jc", seed=42)
```

## File I/O

```python
from cyanea import io

# VCF
vcf = io.vcf_stats("variants.vcf")
print(f"Variants: {vcf.variant_count}, SNVs: {vcf.snv_count}")
variants = io.parse_vcf("variants.vcf")

# SAM (parse_bam and bam_stats do the same for BAM)
records = io.parse_sam("alignments.sam")
sam = io.sam_stats("alignments.sam")

# BED/GFF3
bed = io.bed_stats("regions.bed")
gff = io.gff3_stats("annotations.gff3")
```

## Omics

```python
from cyanea import omics

Interval = omics.PyGenomicInterval
a = [Interval("chr1", 100, 200), Interval("chr1", 150, 300)]
b = [Interval("chr1", 180, 400)]

merged = omics.merge_intervals(a)            # chr1:100-300
shared = omics.intersect_intervals(a, b)
print(omics.jaccard_index(a, b))

# A liftover needs the text of a UCSC chain file
chain = omics.parse_chain("chain 1000 chr1 1000 + 0 1000 chr1 1100 + 100 1100 1\n1000\n\n")
lifted = omics.liftover(chain, Interval("chr1", 10, 20))
print(lifted.chrom, lifted.start, lifted.end)
```

## Single-Cell

```python
from cyanea import sc

# 6 cells with 3 genes each, row by row
counts = [9, 1, 0, 8, 2, 0, 9, 0, 1, 0, 1, 9, 1, 0, 8, 0, 2, 9]

# Preprocessing: scale each cell to 10,000 counts, then log1p
normalized = sc.normalize_total(counts, n_features=3)

# Clustering
graph = sc.neighbors(normalized, n_features=3, n_neighbors=2)
clusters = sc.leiden(graph.distances, graph.connectivities, n_obs=6, resolution=1.0)

# Trajectory
dm = sc.diffusion_map(normalized, n_features=3, n_components=2)
pseudotime = sc.dpt(dm.components, dm.eigenvalues, 0)

# Markers
markers = sc.rank_genes_groups(normalized, 3, ["a", "a", "a", "b", "b", "b"])

# Integration
corrected = sc.combat(normalized, 3, ["run1", "run2", "run1", "run2", "run1", "run2"])
```

## Error Handling

```python
from cyanea import io, seq

try:
    dna = seq.DnaSequence(b"ATCGXYZ")
except ValueError as e:
    print(f"Invalid sequence: {e}")

try:
    stats = io.vcf_stats("missing.vcf")
except IOError as e:
    print(f"File error: {e}")
```
