"""Local JSONL solver projection and separate answer grading."""

import argparse, json, math, shlex, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from records import report, trace


def solver_view(row):
    slug, prompt = row["task_slug"], row["prompt"]
    figures = row.get("figures", [])
    if (
        not isinstance(slug, str)
        or not isinstance(prompt, str)
        or not isinstance(figures, list)
        or not all(isinstance(f, str) for f in figures)
    ):
        raise ValueError("invalid solver fields")
    return dict(task_slug=slug, prompt=prompt, figures=figures)


def invoke(cmd, payload):
    return subprocess.run(
        shlex.split(cmd),
        input=json.dumps(payload),
        text=True,
        stdout=subprocess.PIPE,
        check=True,
        timeout=300,
    ).stdout.strip()


def grade(root, row, answer, grader):
    refs = {}
    for key in ("golden_solution", "rubric"):
        path = row.get(key + "_path") or (
            row.get("golden_path") if key == "golden_solution" else None
        )
        if path:
            file = (root / path).resolve()
            file.relative_to(root.resolve())
            refs[key] = file.read_text()
        elif key in row:
            refs[key] = row[key]
    if not refs:
        return None
    if grader:
        score = float(invoke(grader, dict(**solver_view(row), answer=answer, **refs)))
        if not math.isfinite(score) or not 0 <= score <= 1:
            raise ValueError("score outside [0,1]")
        return score
    if "golden_solution" in refs:
        return float(answer.strip() == refs["golden_solution"].strip())
    return None


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument("--razavi-dir", type=Path, required=True)
    parser.add_argument("--trace-dir", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=Path("results"))
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--answers", type=Path)
    source.add_argument("--solver")
    parser.add_argument("--grade", action="store_true")
    parser.add_argument("--grader")
    parser.add_argument("--mode", choices=["prepare", "solve", "grade"])
    parser.add_argument("--model")
    parser.add_argument("--base-url")
    parser.add_argument("--api-key-file", type=Path)
    parser.add_argument("--text-only", action="store_true")
    parser.add_argument("--workers", type=int, choices=range(1, 7), default=5)
    args = parser.parse_args(argv)
    if args.mode:
        from razavi_adapter.endpoint import run
        if args.mode != "prepare" and not all((args.model, args.base_url, args.api_key_file)):
            parser.error("endpoint mode needs model, base URL and key file")
        return run(args, solver_view)
    answers = json.loads(args.answers.read_text()) if args.answers else {}
    scores = []
    attempted = 0
    begin = time.time_ns()
    with (args.razavi_dir / "data/tasks.jsonl").open() as stream:
        for line in stream:
            if not line.strip():
                continue
            start = time.time_ns()
            row = json.loads(line)
            view = solver_view(row)
            slug = view["task_slug"]
            if not args.solver and not args.answers:
                print(json.dumps(view, ensure_ascii=False))
            elif not args.solver and slug not in answers:
                continue
            else:
                attempted += 1
                answer = invoke(args.solver, view) if args.solver else answers[slug]
                if args.grade or args.grader:
                    score = grade(args.razavi_dir, row, answer, args.grader)
                    if score is not None:
                        scores.append(score)
            trace(args.trace_dir, slug, start, "adapter")
    summary = dict(
        attempted=attempted,
        scored=len(scores),
        avg_score=sum(scores) / len(scores) if scores else None,
        latency_ms=(time.time_ns() - begin) // 1000000,
        protocol_version="local-v1",
    )
    report(args.output, "summary", summary, [summary])
    return summary


if __name__ == "__main__":
    main()
