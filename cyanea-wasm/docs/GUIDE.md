# cyanea-wasm Usage Guide

## Installation

The package is not on npm yet. Build it from this repository:

```bash
cd cyanea-wasm
npm install
npm run build   # needs wasm-pack
```

## Quick Start

Load the WASM module once. After that every function is synchronous.

```javascript
import init from '@cyanea/bio/pkg';
import { Seq, Align, Stats } from '@cyanea/bio';

await init();

console.log(Seq.gcContent('ATCGATCG'));               // 50 (percent)
console.log(Align.alignDna('ACGT', 'ACGTT', 'global').score);
console.log(Stats.describe([1, 2, 3, 4, 5]).mean);    // 3
```

## Return Values and Errors

The functions of the wrapper return typed values. A failure throws a `CyaneaError`:

```javascript
import { Align, CyaneaError } from '@cyanea/bio';

try {
  Align.alignDna('ACGT', 'ACGT', 'diagonal');
} catch (e) {
  if (e instanceof CyaneaError) console.error(e.message);
}
```

The raw functions in `@cyanea/bio/pkg` return JSON strings instead: `{"ok": value}` on success and `{"error": "message"}` on failure. They also take 64-bit integers, such as seeds, as `BigInt`.

```javascript
import { align_dna } from '@cyanea/bio/pkg';

const result = JSON.parse(align_dna('ACGT', 'ACGTT', 'global'));
console.log(result.ok.score);
```

## TypeScript Types

```typescript
import type { AlignmentResult, DescriptiveStats, MolecularProperties } from '@cyanea/bio/types';
```

## Module Examples

Functions whose parameter names end in `Json` take a JSON string.

### Sequence Analysis

```javascript
import { Seq } from '@cyanea/bio';

const fasta = Seq.parseFasta('>seq1\nATCGATCG\n>seq2\nGGCCTTAA');
const rc = Seq.reverseComplement('ATCG'); // "CGAT"
const protein = Seq.translate('ATGAAAGGG');
const fold = Seq.rnaFoldNussinov('GCGCAAUAGCGC');
```

### Alignment

The aligned sequences are byte arrays and the CIGAR is a list of operations. Convert them for display:

```javascript
import { Align } from '@cyanea/bio';

const aln = Align.alignDnaCustom('ACGTACGT', 'ACGTGCGT', 'local', 2, -1, -5, -2);
console.log(String.fromCharCode(...aln.aligned_query));

const msa = Align.progressiveMsa(JSON.stringify(['ACGT', 'ACGTT', 'ACGT']), 1, -1, -2, -1);
const ops = Align.parseCigar('4M1I3M');
```

### Statistics

```javascript
import { Stats } from '@cyanea/bio';

const ttest = Stats.tTestTwoSample([1, 2, 3], [4, 5, 6], false);
const km = Stats.kaplanMeier('[1,2,3,5,7]', '[true,true,false,true,false]');
const drift = Stats.wrightFisher(100, 0.5, 50, 42);
```

### Machine Learning

```javascript
import { ML } from '@cyanea/bio';

// Row-major data with 2 features
const data = [0, 0, 0.1, 0.2, 5, 5, 5.1, 5.2];
const pca = ML.pca(data, 2, 1);
const clusters = ML.kmeans(data, 2, 2, 300, 42);
const forest = ML.randomForestClassify(JSON.stringify(data), 2, '[0,0,1,1]', 10, 3, 42);
```

### Chemistry

```javascript
import { Chem } from '@cyanea/bio';

const props = Chem.properties('c1ccccc1O');
const canonical = Chem.canonical('OC1=CC=CC=C1');
const similarity = Chem.tanimoto('c1ccccc1', 'c1ccccc1O');
const maccs = Chem.maccsFingerprint('c1ccccc1O');
```

### Structural Biology

```javascript
import { StructBio } from '@cyanea/bio';

const info = StructBio.pdbInfo(pdbText);
const ss = StructBio.secondaryStructure(pdbText);
const contacts = StructBio.contactMap(pdbText, 8.0);
```

### Phylogenetics

```javascript
import { Phylo } from '@cyanea/bio';

const tree = Phylo.newickInfo('((A:0.1,B:0.2):0.3,C:0.4);');
const nj = Phylo.buildNj(['A', 'B', 'C'], [[0, 1, 2], [1, 0, 1.5], [2, 1.5, 0]]);
const coalescent = Phylo.simulateCoalescent(10, 1000, 42);
```

### I/O

```javascript
import { IO } from '@cyanea/bio';

const bed = IO.parseBed('chr1\t100\t200\n');
const graph = IO.parseGfa('S\ts1\tACGT\n');
```

### Omics

```javascript
import { Omics } from '@cyanea/bio';

const merged = Omics.mergeIntervals(JSON.stringify([
  { chrom: 'chr1', start: 100, end: 200 },
  { chrom: 'chr1', start: 150, end: 300 },
]));

// For each node, a list of [neighbor, weight] pairs
const moran = Omics.moransI('[1,2,3]', '[[[1,1]],[[0,1],[2,1]],[[1,1]]]');
```

## Web Worker Usage

`CyaneaWorker` runs the same functions off the main thread and returns promises:

```typescript
import { CyaneaWorker } from '@cyanea/bio/client';

const worker = new CyaneaWorker();
await worker.ready();
const result = await worker.Align.alignDna('ACGTACGT', 'ACGTGCGT', 'local');
worker.terminate();
```
