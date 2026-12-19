import json, time, uuid


def trace(directory, name, start, child, error=None, interval=None):
    directory.mkdir(parents=True, exist_ok=True)
    end = time.time_ns()
    tid = f"{start}-{uuid.uuid4().hex}"
    common = dict(status="error" if error else "ok", error=error)
    spans = []
    for i, (kind, label, (a, b)) in enumerate(
        [
            ("benchmark_task", name, (start, end)),
            (child, child, interval or (start, end)),
        ]
    ):
        spans.append(
            dict(
                span_id=str(i),
                parent_span_id="0" if i else None,
                kind=kind,
                name=label,
                summary=label,
                started_at=a,
                duration_ms=(b - a) // 1000000,
                **common,
            )
        )
    record = dict(
        trace_id=tid,
        session_id=name,
        project_id=None,
        started_at=start,
        ended_at=end,
        duration_ms=(end - start) // 1000000,
        model_steps=0,
        spans=spans,
        **common,
    )
    tmp = directory / (tid + ".tmp")
    tmp.write_text(json.dumps(record))
    tmp.rename(directory / (tid + ".json"))


def report(folder, name, data, rows):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / (name + ".json")).write_text(
        json.dumps(data, indent=2, allow_nan=False) + "\n"
    )
    lines = [
        "| " + " | ".join(rows[0]) + " |",
        "| " + " | ".join(["---"] * len(rows[0])) + " |",
    ]
    lines.extend("| " + " | ".join(map(str, r.values())) + " |" for r in rows)
    (folder / (name + ".md")).write_text("\n".join(lines) + "\n")
