# Nirmal and Dreamer experiment archive

This archive records the local experiment workspace shared during Nirmal
compiler and Dreamer work. It preserves experiment source, build and audit
scripts, reports, raw benchmark measurements, and retained binaries. The
historical executable samples and the general checked engine are distinct
configurations. Historical timings describe the recorded Cloud host.

The archive was split into numbered chunks so it can be transferred through
the GitHub Git data API. On Linux, clone this branch, enter this directory
and verify then reassemble the archive:

```sh
sha256sum -c PARTS.sha256
cat nirmal-worker-experiments.tar.xz.part-* > nirmal-worker-experiments.tar.xz
sha256sum -c ARCHIVE.sha256
tar -xJf nirmal-worker-experiments.tar.xz
```

See `nirmal-worker-experiments/SCORECARD.md` for the experiment index.
The archive records inputs and exact measurements retained from prior runs.
Some historical experiment scripts refer to the original Cloud scratch
directories. For a clean checkout, use `benchmarks/dreamer` and the Dreamer
Actions workflow to reproduce the matched comparison.
