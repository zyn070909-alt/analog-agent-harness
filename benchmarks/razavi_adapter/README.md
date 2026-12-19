# Local Razavi adapter

Run from the repository root with Python 3.8+. Keep inputs and outputs outside the checkout.

    python3 benchmarks/razavi_adapter/adapter.py --razavi-dir ~/razavi-bench \
      --trace-dir "$IC_AGENT_STATE_DIR/traces" --output /tmp/razavi-results

Default mode prints one solver JSON object per line with task_slug, prompt and relative
figure paths. It counts zero attempts. The local loader decodes the entire manifest
line (which may include inline references). Only the three public fields are passed
to the solver. No reference files are opened without grading. Use a trusted local
command with --solver 'python3 /path/solve.py' reading one object on stdin and
returning plain text. This process interface does not sandbox filesystem access.
For isolation run the solver separately with projected JSON and figure-only access,
then supply --answers /path/answers.json mapping slugs to strings.

Add --grade for trimmed exact golden text comparison, or --grader 'python3 /path/judge.py'
for rubric grading. A trusted local judge receives the solver object plus answer and
available golden_solution and rubric, and prints a number in [0,1]. Manifest
golden_solution_path (alias golden_path) and rubric_path resolve under the dataset
root and override inline values. Missing references or rubric-only cases without a
judge remain unscored. This local protocol does not claim official scoring parity.
summary.json and summary.md report mean over scored attempts and total elapsed time.
