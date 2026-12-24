# cyanea-wasm API Reference

WebAssembly bindings for browser-based bioinformatics. Wraps all domain crates into a JSON-based interface for JavaScript/TypeScript consumption.

## Status: Complete

All bindings implemented with `wasm-bindgen` annotations (behind `wasm` feature flag). Functions accept simple types (strings, numbers) and return JSON strings. The TypeScript wrapper (`ts/index.ts`) parses them and returns typed values.

## Error Handling (`error.rs`)

| Function | Description |
|----------|-------------|
| `wasm_ok<T: Serialize>(val) -> String` | Wrap success as `{"ok": value}` |
| `wasm_err(msg) -> String` | Wrap error as `{"error": message}` |
| `wasm_result<T: Serialize>(r) -> String` | Wrap `Result<T>` as JSON |

## Sequence Module (`seq.rs`)

| Function | Description |
|----------|-------------|
| `parse_fasta(data)` | Parse FASTA from a string and return JSON |
| `gc_content_json(seq)` | GC content of a raw nucleotide string, returned as JSON |
| `reverse_complement(seq)` | Reverse complement of a DNA sequence string, returned as JSON |
| `transcribe(seq)` | Transcribe DNA to RNA, returned as JSON |
| `translate(seq)` | Translate DNA to protein (standard codon table), returned as JSON |
| `validate(seq, alphabet)` | Validate a sequence against an alphabet ("dna", "rna", or "protein") |
| `parse_fastq(data)` | Parse FASTQ from a string and return JSON array of records |
| `parse_paired_fastq(r1_data, r2_data, validation)` | Parse paired FASTQ data from two separate strings |
| `parse_interleaved_fastq(data, validation)` | Parse interleaved FASTQ data (alternating R1/R2 records) |
| `trim_fastq(data, config_json)` | Trim single-end FASTQ records |
| `trim_paired_fastq(r1_data, r2_data, config_json, orphan_policy)` | Trim paired FASTQ records |
| `minhash_sketch(seq, k, sketch_size)` | Create a MinHash sketch of a nucleotide sequence |
| `minhash_compare(seq_a, seq_b, k, sketch_size)` | Compare two sequences using MinHash and return similarity metrics |
| `rna_fold_nussinov(seq)` | Predict RNA secondary structure using the Nussinov algorithm (maximize base pairs) |
| `rna_fold_zuker(seq)` | Predict RNA secondary structure using the Zuker MFE algorithm |
| `protein_props(seq)` | Compute basic protein sequence properties |
| `simulate_reads(ref_seq, config_json)` | Simulate sequencing reads from a reference sequence |
| `codon_usage(seq)` | Compute codon usage from a coding DNA sequence |
| `assembly_stats_json(contigs_json)` | Compute assembly statistics from a set of contigs |

## Alignment Module (`align.rs`)

| Function | Description |
|----------|-------------|
| `align_dna(query, target, mode)` | Align two DNA sequences with default scoring (+2/-1/-5/-2) |
| `align_dna_custom(query, target, mode, match_score, mismatch_score, gap_open, gap_extend)` | Align two DNA sequences with custom scoring parameters |
| `align_protein(query, target, mode, matrix)` | Align two protein sequences using a named substitution matrix |
| `align_batch(pairs_json, mode, match_score, mismatch_score, gap_open, gap_extend)` | Batch-align multiple sequence pairs with custom scoring |
| `parse_cigar(cigar)` | Parse a SAM CIGAR string and return the operations as JSON |
| `validate_cigar(cigar)` | Validate a CIGAR string against SAM spec rules |
| `cigar_stats(cigar)` | Compute statistics from a CIGAR string |
| `cigar_to_alignment(cigar, query, target)` | Reconstruct gapped alignment from CIGAR + ungapped sequences |
| `alignment_to_cigar(query, target)` | Extract CIGAR from a gapped alignment (using =/X distinction) |
| `generate_md_tag(cigar, query, reference)` | Generate a SAM MD:Z tag from CIGAR + ungapped sequences |
| `merge_cigar(cigar)` | Merge adjacent same-type CIGAR operations |
| `reverse_cigar(cigar)` | Reverse CIGAR operation order |
| `collapse_cigar(cigar)` | Collapse =/X operations into M (alignment match) |
| `hard_clip_to_soft(cigar)` | Convert hard clips (H) to soft clips (S) |
| `split_cigar(cigar, ref_pos)` | Split CIGAR at a reference coordinate, returning two CIGAR strings |
| `progressive_msa(seqs_json, match_score, mismatch_score, gap_open, gap_extend)` | Perform progressive multiple sequence alignment |
| `poa_consensus(seqs_json)` | Compute a POA consensus from multiple sequences |
| `align_banded(query, target, mode, bandwidth, match_score, mismatch_score, gap_open, gap_extend)` | Perform banded alignment between two sequences |

## Statistics Module (`stats.rs`)

| Function | Description |
|----------|-------------|
| `describe(data_json)` | Compute descriptive statistics from a JSON array of numbers |
| `pearson(x_json, y_json)` | Pearson correlation between two JSON arrays |
| `t_test(data_json, mu)` | One-sample t-test on a JSON array against hypothesised mean `mu` |
| `spearman(x_json, y_json)` | Spearman rank correlation between two JSON arrays |
| `t_test_two_sample(x_json, y_json, equal_var)` | Two-sample t-test (Student's or Welch's) on two JSON arrays |
| `mann_whitney_u(x_json, y_json)` | Mann-Whitney U test (non-parametric) on two JSON arrays |
| `bonferroni(p_json)` | Bonferroni p-value correction on a JSON array of p-values |
| `benjamini_hochberg(p_json)` | Benjamini-Hochberg FDR correction on a JSON array of p-values |
| `kaplan_meier(times_json, status_json)` | Kaplan-Meier survival curve from JSON arrays of times and event status |
| `log_rank_test(times1_json, status1_json, times2_json, status2_json)` | Log-rank test comparing survival between two groups |
| `cox_ph(times_json, status_json, covariates_json, n_covariates)` | Cox proportional hazards regression |
| `wright_fisher(pop_size, initial_freq, n_generations, seed)` | Wright-Fisher allele frequency drift simulation |
| `permutation_test(values_json, group_sizes_json, n_permutations, seed)` | Permutation test: generates a null distribution of mean differences between groups |
| `bootstrap_ci(data_json, n_bootstrap, seed)` | Bootstrap confidence interval: generates a null distribution of means via bootstrap resampling |
| `shannon_index(counts_json)` | Shannon diversity index from a JSON array of species counts |
| `simpson_index(counts_json)` | Simpson diversity index from a JSON array of species counts |
| `bray_curtis(a_json, b_json)` | Bray-Curtis dissimilarity between two samples (JSON arrays of counts) |
| `fst_hudson(pop1_json, pop2_json)` | Hudson's Fst estimator between two populations |
| `tajimas_d(segregating_sites, n_sequences, avg_pairwise_diff)` | Tajima's D statistic from pre-computed summary values |

## ML Module (`ml.rs`)

| Function | Description |
|----------|-------------|
| `kmer_count(seq, k)` | Count k-mers in a nucleotide/protein sequence string |
| `euclidean_distance(a_json, b_json)` | Euclidean distance between two JSON arrays of numbers |
| `manhattan_distance(a_json, b_json)` | Manhattan distance between two JSON arrays of numbers |
| `hamming_distance(a, b)` | Hamming distance between two raw strings (byte-level comparison) |
| `cosine_similarity(a_json, b_json)` | Cosine similarity between two JSON arrays of numbers |
| `umap(data_json, n_features, n_components, n_neighbors, min_dist, n_epochs, metric)` | UMAP dimensionality reduction |
| `pca(data_json, n_features, n_components)` | PCA dimensionality reduction |
| `tsne(data_json, n_features, n_components, perplexity, learning_rate, n_iter, seed)` | t-SNE dimensionality reduction |
| `kmeans(data_json, n_features, n_clusters, max_iter, seed)` | K-means clustering |
| `random_forest_classify(data_json, n_features, labels_json, n_trees, max_depth, seed)` | Random forest classification |
| `gbdt_regression(data_json, n_features, targets_json, n_estimators, learning_rate, max_depth, seed)` | Gradient boosted decision tree regression |
| `gbdt_classify(data_json, n_features, labels_json, n_estimators, learning_rate, max_depth, seed)` | Gradient boosted decision tree classification |
| `hmm_viterbi(n_states, n_symbols, initial_json, transition_json, emission_json, observations_json)` | HMM Viterbi decoding |
| `hmm_likelihood(n_states, n_symbols, initial_json, transition_json, emission_json, observations_json)` | HMM log-likelihood of an observation sequence |
| `confusion_matrix(actual_json, predicted_json)` | Compute a confusion matrix from actual and predicted labels |
| `roc_curve(scores_json, labels_json)` | Compute the ROC curve from predicted scores and binary labels |
| `pr_curve(scores_json, labels_json)` | Compute the precision-recall curve from predicted scores and binary labels |
| `cross_validate_rf(data_json, n_features, labels_json, k, seed)` | K-fold cross-validation with a random forest classifier |
| `feature_importance_variance(data_json, n_features, threshold)` | Feature selection via variance threshold |

## Chemistry Module (`chem.rs`)

| Function | Description |
|----------|-------------|
| `smiles_properties(smiles)` | Parse SMILES and return molecular properties as JSON |
| `canonical(smiles)` | Generate canonical SMILES from an input SMILES string |
| `smiles_fingerprint(smiles, radius, n_bits)` | Compute a Morgan fingerprint and return set bits as JSON |
| `tanimoto(smiles1, smiles2)` | Tanimoto similarity between two SMILES strings |
| `smiles_substructure(molecule, pattern)` | Check for substructure match between molecule and pattern SMILES |
| `parse_sdf(sdf_text)` | Parse an SDF string and return molecule summaries as JSON |
| `maccs_fingerprint(smiles)` | Compute a MACCS 166-key structural fingerprint from a SMILES string |
| `embed_conformer(smiles, seed, use_torsion_prefs, max_minimize_steps)` | Embed a single 3D conformer from SMILES |
| `embed_conformers(smiles, max_conformers, rmsd_threshold, seed)` | Embed multiple 3D conformers from SMILES with RMSD pruning |
| `uff_energy_js(smiles)` | Compute UFF energy for a SMILES string (auto-embeds 3D coordinates) |
| `mmff94_energy_js(smiles)` | Compute MMFF94 energy for a SMILES string (auto-embeds 3D coordinates) |
| `minimize_uff(smiles, max_steps, gradient_threshold)` | Minimize UFF energy for a SMILES string (auto-embeds, then minimizes) |
| `minimize_mmff94(smiles, max_steps, gradient_threshold)` | Minimize MMFF94 energy for a SMILES string |
| `apply_reaction_js(smiles, smirks)` | Apply a SMIRKS reaction to a molecule |
| `retrosynthetic_disconnect(smiles)` | Find retrosynthetic disconnections for a target SMILES |
| `atom_atom_mapping(smiles1, smiles2)` | Compute atom-atom mapping between two SMILES strings |
| `gasteiger_charges_js(smiles)` | Compute Gasteiger-Marsili partial charges from SMILES |
| `tanimoto_maccs(smiles1, smiles2)` | Compute Tanimoto similarity between two SMILES strings using MACCS fingerprints |

## Structural Biology Module (`struct_bio.rs`)

| Function | Description |
|----------|-------------|
| `pdb_info(pdb_text)` | Parse PDB text and return structure info as JSON |
| `pdb_secondary_structure(pdb_text)` | Assign secondary structure from PDB text and return JSON |
| `rmsd(coords1_json, coords2_json)` | Compute RMSD between two coordinate sets (JSON arrays of `[x,y,z]`) |
| `contact_map(pdb_text, cutoff)` | Compute a CA-CA contact map from PDB text and return contacts below cutoff as JSON |
| `ramachandran_analysis(pdb_text)` | Generate a Ramachandran report from PDB text and return JSON |
| `parse_mmcif(text)` | Parse mmCIF text and return structure info as JSON |
| `kabsch_align(coords1_json, coords2_json)` | Kabsch superposition on two coordinate sets (JSON arrays of `[x,y,z]`) |

## Phylogenetics Module (`phylo.rs`)

| Function | Description |
|----------|-------------|
| `newick_info(newick)` | Parse a Newick string and return tree info as JSON |
| `evolutionary_distance(seq1, seq2, model)` | Compute evolutionary distance between two sequences |
| `build_upgma(labels_json, matrix_json)` | Build a UPGMA tree from a distance matrix |
| `build_nj(labels_json, matrix_json)` | Build a Neighbor-Joining tree from a distance matrix |
| `rf_distance(newick1, newick2)` | Robinson-Foulds distance between two Newick trees |
| `parse_nexus(text)` | Parse a NEXUS format string and return file contents as JSON |
| `write_nexus(taxa_json, trees_json)` | Write a NEXUS file from taxa and trees JSON |
| `simulate_evolution(newick_str, seq_length, model, seed)` | Simulate sequence evolution along a phylogenetic tree |
| `simulate_coalescent(n_samples, pop_size, seed)` | Simulate a coalescent (Kingman) tree for a constant-size population |
| `simulate_coalescent_growth(n_samples, pop_size, growth_rate, seed)` | Simulate a coalescent tree with exponential population growth |

## I/O Module (`io.rs`)

| Function | Description |
|----------|-------------|
| `pileup_from_sam(sam_text)` | Generate pileup from SAM text |
| `depth_stats_from_sam(sam_text)` | Compute depth statistics from SAM text |
| `pileup_to_mpileup_text(sam_text)` | Convert SAM text to mpileup format |
| `parse_vcf_text(text)` | Parse VCF text and return variants as JSON |
| `parse_bed_text(text)` | Parse BED text and return records as JSON |
| `parse_gff3_text(text)` | Parse GFF3 text and return gene models as JSON |
| `parse_blast_xml(xml)` | Parse BLAST XML output and return results as JSON |
| `parse_bedgraph(text)` | Parse bedGraph text and return records as JSON |
| `parse_gfa(text)` | Parse GFA text and return graph summary as JSON |
| `ncbi_fetch_url(db, ids, rettype)` | Build an NCBI Entrez efetch URL for the given database and IDs |

## Omics Module (`omics.rs`)

| Function | Description |
|----------|-------------|
| `merge_intervals(json)` | Merge overlapping intervals |
| `intersect_intervals(a_json, b_json)` | Intersect two interval sets, returning overlapping sub-regions |
| `subtract_intervals(a_json, b_json)` | Subtract intervals in `b` from intervals in `a` |
| `complement_intervals(json, genome_json)` | Complement of intervals with respect to a genome |
| `closest_intervals(a_json, b_json)` | Find the closest interval in `b` for each interval in `a` |
| `jaccard_intervals(a_json, b_json)` | Jaccard similarity between two interval sets |
| `make_windows(genome_json, window_size)` | Generate non-overlapping tiling windows across a genome |
| `liftover_interval(chain_text, chrom, start, end)` | Liftover a single genomic interval using a UCSC chain file |
| `annotate_variant(variant_json, genes_json)` | Annotate a variant against a set of genes |
| `cbs_segment(positions_json, values_json, chrom, alpha, min_probes)` | Segment a log2 ratio profile using Circular Binary Segmentation |
| `bisulfite_convert(seq, methylated_json)` | Simulate bisulfite conversion of a DNA sequence |
| `find_cpg_islands(seq, chrom)` | Find CpG islands in a DNA sequence |
| `morans_i(values_json, neighbors_json)` | Compute Moran's I spatial autocorrelation |
| `gearys_c(values_json, neighbors_json)` | Compute Geary's C spatial autocorrelation |
| `sc_normalize(data_json, n_features, target_sum, log1p)` | Normalize cells to a target sum and optionally log-transform |
| `sc_hvg(data_json, n_features, n_top_genes, method)` | Identify highly variable genes |
| `sc_regress_out(data_json, n_features, covariates_json)` | Regress out covariates from the expression matrix |
| `sc_score_genes(data_json, n_features, gene_indices_json)` | Score a set of genes per cell (like scanpy.tl.score_genes) |
| `sc_neighbors(data_json, n_features, n_neighbors, metric)` | Compute a k-nearest neighbors graph |
| `sc_leiden(neighbors_json, resolution)` | Leiden clustering on a precomputed neighbor graph |
| `sc_louvain(neighbors_json, resolution)` | Louvain clustering on a precomputed neighbor graph |
| `sc_diffusion_map(data_json, n_features, n_components)` | Compute a diffusion map embedding |
| `sc_dpt(diffmap_json, root_cell)` | Compute diffusion pseudotime |
| `sc_paga(neighbors_json, clusters_json)` | Compute PAGA graph abstraction |
| `sc_rank_genes(data_json, n_features, clusters_json, method)` | Rank genes per cluster (differential expression) |
| `sc_filter_markers(markers_json, log2fc, min_pct, padj)` | Filter marker genes by fold-change, pct, and p-value thresholds |
| `sc_harmony(data_json, n_features, batch_json, n_clusters)` | Run Harmony batch correction |
| `sc_combat(data_json, n_features, batch_json)` | Run ComBat batch correction |

## Core Utilities Module (`core_utils.rs`)

| Function | Description |
|----------|-------------|
| `sha256(data)` | SHA-256 hash of a string, returned as JSON hex string |
| `zstd_compress(data, level)` | Compress a string with zstd at the given level, return JSON byte array (needs the `compress` feature, not available in the browser) |
| `zstd_decompress(data_json)` | Decompress zstd data from a JSON byte array, return JSON string (needs the `compress` feature, not available in the browser) |

## Feature Flags

| Flag | Default | Description |
|------|---------|-------------|
| `wasm` | No | Enables `wasm-bindgen` annotations on all public functions |
| `compress` | No | Adds the zstd functions. Native targets only |

## Dependencies

- `cyanea-core`, `cyanea-seq`, `cyanea-io`, `cyanea-align`, `cyanea-stats`, `cyanea-ml`, `cyanea-chem`, `cyanea-struct`, `cyanea-phylo`, `cyanea-omics`
- `serde`, `serde_json` -- JSON serialization
- `wasm-bindgen` (optional, behind `wasm` feature)
