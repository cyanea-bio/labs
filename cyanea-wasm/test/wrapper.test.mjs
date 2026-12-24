// Runs the TypeScript wrapper against the built WASM package.
// Build both first: npm run build. Then: npm test.
//
// Every returned object must have exactly the fields that ts/types.ts declares.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, test } from "node:test";

import init from "../pkg/cyanea_wasm.js";
import { Align, Chem, Core, IO, ML, Omics, Phylo, Seq, Stats, StructBio } from "../ts/index.js";

const read = (path) => readFileSync(new URL(path, import.meta.url));

const interfaces = new Map();
for (const [, name, body] of read("../ts/types.ts")
  .toString()
  .matchAll(/export interface (\w+) \{([\s\S]*?)\n\}/g)) {
  interfaces.set(name, [...body.matchAll(/^ {2}(\w+)\??:/gm)].map((m) => m[1]).sort());
}

function assertShape(value, name) {
  const object = Array.isArray(value) ? value[0] : value;
  assert.ok(object, `${name}: no value to check`);
  assert.deepEqual(Object.keys(object).sort(), interfaces.get(name), name);
  return value;
}

const json = JSON.stringify;

before(async () => {
  await init({ module_or_path: read("../pkg/cyanea_wasm_bg.wasm") });
});

const atom = (serial, name, residue, seq, x, y, z) =>
  `ATOM  ${String(serial).padStart(5)}  ${name.padEnd(3)} ${residue} A${String(seq).padStart(4)}    ` +
  [x, y, z].map((v) => v.toFixed(3).padStart(8)).join("") +
  `  1.00  0.00           ${name[0]}`;
const pdb = [
  ...[0, 1, 2, 3].flatMap((i) => [
    atom(4 * i + 1, "N", "ALA", i + 1, 3.8 * i, 0, 0),
    atom(4 * i + 2, "CA", "ALA", i + 1, 3.8 * i + 1.4, 0.3, 0),
    atom(4 * i + 3, "C", "ALA", i + 1, 3.8 * i + 2.4, 1.2, 0.5),
    atom(4 * i + 4, "O", "ALA", i + 1, 3.8 * i + 2.3, 2.4, 0.2),
  ]),
  "END",
].join("\n");

test("Seq", () => {
  assertShape(Seq.parseFasta(">a\nACGT\n"), "FastaStats");
  assertShape(Seq.parseFastq("@r\nACGT\n+\nIIII\n"), "FastqRecord");
  assert.equal(Seq.gcContent("ATCGATCG"), 50); // a percentage
  assertShape(Seq.minhashSketch("ACGTACGTACGT", 4, 8), "MinHashSketch");
  assertShape(Seq.minhashCompare("ACGTACGTACGT", "ACGTACGTTCGT", 4, 8), "MinHashComparison");
  assertShape(Seq.rnaFoldNussinov("GGGAAACCC"), "RnaStructure");
  assertShape(Seq.rnaFoldZuker("GGGAAACCC"), "RnaStructure");
  assertShape(Seq.proteinProperties("MKWVTF"), "ProteinProperties");
  assertShape(Seq.simulateReads("ACGT".repeat(100), json({ read_length: 50, coverage: 2 })), "SimulatedRead");
  assertShape(Seq.codonUsage("ATGAAA"), "CodonUsage");
  assertShape(Seq.assemblyStats(json(["ACGTACGT", "ACGT"])), "AssemblyStats");
});

test("Align", () => {
  assertShape(Align.alignDna("ACGT", "ACGTT", "global"), "AlignmentResult");
  assertShape(Align.alignDnaCustom("ACGT", "ACGTT", "local", 2, -1, -5, -2), "AlignmentResult");
  assertShape(Align.alignProtein("MKWVT", "MKWIT", "global", "blosum62"), "AlignmentResult");
  assertShape(Align.alignBanded("ACGT", "ACGT", "global", 5, 2, -1, -5, -2), "AlignmentResult");
  assertShape(Align.cigarStats("4=1I3="), "CigarStats");
  assertShape(Align.progressiveMsa(json(["ACGT", "ACGTT"]), 2, -1, -5, -2), "MsaResult");
  assertShape(Align.poaConsensus(json(["ACGT", "ACGT"])), "PoaConsensus");
});

test("Stats", () => {
  assertShape(Stats.describe([1, 2, 3, 4]), "DescriptiveStats");
  assertShape(Stats.tTest([1, 2, 3], 0), "TestResult");
  const times = json([1, 2, 3, 5, 7]);
  const status = json([true, true, false, true, false]);
  assertShape(assertShape(Stats.kaplanMeier(times, status), "KmResult").steps, "KmStep");
  assertShape(Stats.logRankTest(times, status, times, status), "LogRankResult");
  assertShape(Stats.coxPh(times, status, json([1, 0, 1, 1, 0]), 1), "CoxPhResult");
  assertShape(Stats.wrightFisher(50, 0.5, 10, 42), "WrightFisherResult");
  assert.equal(Stats.permutationTest(json([1, 2, 3, 4]), json([2, 2]), 20, 42).length, 20);
  assert.equal(Stats.bootstrapCi(json([1, 2, 3]), 20, 42).length, 20);
  assertShape(Stats.fstHudson(json([[1, 0, 1], [0, 0, 1]]), json([[1, 1, 1], [1, 0, 1]])), "FstResult");
  assertShape(Stats.tajimasD(10, 20, 3.5), "TajimaD");
});

test("ML", () => {
  const data = [0, 0, 0.1, 0.2, 5, 5, 5.1, 5.2, 0.2, 0.1, 5.2, 5.1];
  const labels = json([0, 0, 1, 1, 0, 1]);
  assertShape(ML.kmerCount("ACGTACGT", 3), "KmerCounts");
  assertShape(ML.pca(data, 2, 1), "PcaResult");
  assertShape(ML.umap(data, 2, 2, 3, 0.1, 10, "euclidean"), "UmapResult");
  assertShape(ML.tsne(data, 2, 2, 1.5, 100, 10, 42), "TsneResult");
  assertShape(ML.kmeans(data, 2, 2, 50, 42), "KmeansResult");
  assertShape(ML.randomForestClassify(json(data), 2, labels, 5, 3, 42), "RandomForestResult");
  assertShape(ML.gbdtRegression(json(data), 2, json([0, 0, 1, 1, 0, 1]), 5, 0.1, 2, 42), "GbdtRegressionResult");
  assertShape(ML.gbdtClassify(json(data), 2, labels, 5, 0.1, 2, 42), "GbdtClassifyResult");
  const hmm = [2, 2, json([0.5, 0.5]), json([0.9, 0.1, 0.1, 0.9]), json([0.8, 0.2, 0.2, 0.8]), json([0, 0, 1])];
  assertShape(ML.hmmViterbi(...hmm), "HmmViterbiResult");
  assert.ok(ML.hmmLikelihood(...hmm) < 0);
  assertShape(ML.confusionMatrix(json([0, 1, 1]), json([0, 1, 0])), "ConfusionMatrix");
  const scores = json([0.1, 0.9, 0.8]);
  const truth = json([false, true, true]);
  assertShape(assertShape(ML.rocCurve(scores, truth), "RocCurve").points, "RocPoint");
  assertShape(assertShape(ML.prCurve(scores, truth), "PrCurve").points, "PrPoint");
  assertShape(ML.crossValidateRf(json(data), 2, labels, 2, 42), "CvResult");
  assertShape(ML.featureImportanceVariance(json(data), 2, 0.1), "FeatureSelection");
});

test("Chem", () => {
  assertShape(Chem.properties("CCO"), "MolecularProperties");
  assertShape(Chem.fingerprint("CCO", 2, 1024), "Fingerprint");
  assertShape(Chem.maccsFingerprint("c1ccccc1O"), "MaccsFingerprint");
  assertShape(Chem.substructure("CCO", "CO"), "SubstructureResult");
  const sdf =
    "methane\n\n\n  1  0  0  0  0  0  0  0  0  0999 V2000\n" +
    "    0.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0\nM  END\n$$$$\n";
  assertShape(Chem.parseSdf(sdf), "SdfMolecule");
});

test("StructBio", () => {
  assertShape(StructBio.pdbInfo(pdb), "StructureInfo");
  assertShape(assertShape(StructBio.secondaryStructure(pdb), "SecondaryStructure").assignments, "SSAssignment");
  assertShape(StructBio.contactMap(pdb, 8), "ContactMap");
  assertShape(StructBio.ramachandran(pdb), "RamachandranEntry");
});

test("Phylo", () => {
  assertShape(Phylo.newickInfo("((A:0.1,B:0.2):0.3,C:0.4);"), "TreeInfo");
  assertShape(Phylo.rfDistance("((A,B),C);", "((A,C),B);"), "RFDistance");
  assertShape(Phylo.simulateEvolution("(A:0.1,B:0.2);", 20, "jc69", 42), "SimulatedAlignment");
  assertShape(Phylo.simulateCoalescent(4, 100, 42), "CoalescentTree");
  assertShape(Phylo.simulateCoalescentGrowth(4, 100, 0.01, 42), "CoalescentTree");
  const nexus = "#NEXUS\nBEGIN TAXA;\nTAXLABELS A B;\nEND;\nBEGIN TREES;\nTREE t = (A:1,B:1);\nEND;\n";
  assertShape(assertShape(Phylo.parseNexus(nexus), "NexusFile").trees, "NamedTree");
});

test("IO", () => {
  const vcf = "##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\nchr1\t10\t.\tA\tG\t50\tPASS\t.\n";
  assertShape(IO.parseVcf(vcf), "VcfVariant");
  assertShape(IO.parseBed("chr1\t10\t20\n"), "BedRecord");
  assertShape(IO.parseGff3("chr1\t.\tgene\t1\t100\t.\t+\t.\tID=g1;Name=G\n"), "Gff3Gene");
  assertShape(IO.parseBedgraph("chr1\t0\t10\t1.5\n"), "BedGraphRecord");
  assertShape(assertShape(IO.parseGfa("S\ts1\tACGT\n"), "GfaGraph").segments, "GfaSegment");
});

test("Omics", () => {
  const a = json([{ chrom: "chr1", start: 100, end: 200 }]);
  const b = json([{ chrom: "chr1", start: 150, end: 300 }]);
  assertShape(Omics.mergeIntervals(a), "GenomicInterval");
  assertShape(Omics.closestIntervals(a, b), "ClosestResult");
  assertShape(Omics.jaccardIntervals(a, b), "JaccardResult");
  assertShape(Omics.makeWindows(json([{ chrom: "chr1", length: 1000 }]), 100), "GenomicInterval");
  const chain = "chain 1000 chr1 1000 + 0 1000 chr1 1000 + 0 1000 1\n1000\n\n";
  assertShape(Omics.liftoverInterval(chain, "chr1", 10, 20), "LiftoverResult");
  const positions = json([...Array(20).keys()].map((i) => i * 100));
  const ratios = json([...Array(20).keys()].map((i) => (i < 10 ? 0 : 1)));
  assertShape(Omics.cbsSegment(positions, ratios, "chr1", 0.01, 3), "CnvSegment");
  assertShape(Omics.findCpgIslands("CG".repeat(200), "chr1"), "CpgIsland");
  const neighbors = json([[[1, 1]], [[0, 1], [2, 1]], [[1, 1], [3, 1]], [[2, 1]]]); // [node, weight];
  assertShape(Omics.moransI(json([1, 2, 3, 4]), neighbors), "SpatialAutocorrelation");
  assertShape(Omics.gearysC(json([1, 2, 3, 4]), neighbors), "GearysC");
});

test("Core", () => {
  assert.equal(Core.sha256("").slice(0, 8), "e3b0c442");
});
