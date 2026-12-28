"""Measure completed Actions runs from their Jobs API records and timestamped logs."""

import argparse
import datetime
import io
import json
import re
import subprocess
import zipfile
from pathlib import Path


def time(value):
    return datetime.datetime.fromisoformat(value.replace("Z", "+00:00"))


def seconds(start, end):
    return round((time(end) - time(start)).total_seconds(), 3)


def cargo(log):
    """Count Cargo's own progress lines. A partial restore can still be a cold build."""
    stats = dict(compiled=0, checked=0, cache="unknown")
    previous = ""
    restore = save = None
    for line in re.sub(r"\x1b\[[0-9;]*m", "", log).splitlines():
        at, _, text = line.lstrip("\ufeff").partition(" ")
        text = text.strip()
        if re.match(r"Compiling [\w-]+ v\d", text):
            stats["compiled"] += 1
        elif re.match(r"Checking [\w-]+ v\d", text):
            stats["checked"] += 1
        elif text.startswith("rustc 1."):
            stats["rustc"] = text.split()[1]
        elif previous == "Cache Key:":
            stats["requested"] = text
        elif text == "... Restoring cache ...":
            restore = at
        elif text == "No cache found.":
            stats["cache"] = "miss"
        elif match := re.match(r'(Found|Restored from) cache key "(.+)" full match: (true|false)', text):
            stats["cache"] = "exact" if match[3] == "true" else "partial"
            stats["matched"] = match[2]
            if match[1] == "Restored from" and restore:
                stats["restore_s"] = seconds(restore, at)
        elif text == "... Saving cache ...":
            save = at
        elif save and re.match(r"Sent \d+ of \d+ \(100(?:\.0+)?%", text):
            stats["save_s"] = seconds(save, at)
        previous = text
    return stats


def report(run, jobs, logs):
    if run["status"] != "completed" or jobs["total_count"] != len(jobs["jobs"]):
        raise ValueError("Expected a completed run and all its jobs")
    active = [j for j in jobs["jobs"] if j["conclusion"] != "skipped" and j["started_at"]]
    if any(j.get("run_id", run["id"]) != run["id"] or
           j.get("run_attempt", run["run_attempt"]) != run["run_attempt"] for j in active):
        raise ValueError("Jobs from different runs or attempts")
    start = run["run_started_at"]
    red = [j["completed_at"] for j in active if j["conclusion"] in ("failure", "timed_out")]
    rows = []
    # Actions includes both a numbered combined log and one file per step.
    # Count the combined log once, in memory. Never extract paths from an archive.
    with zipfile.ZipFile(io.BytesIO(logs)) as archive:
        files = {re.sub(r"^\d+_", "", f)[:-4]: f for f in archive.namelist()
                 if "/" not in f and f.endswith(".txt")}
        for job in active:
            name = job["name"]
            row = dict(job=name, result=job["conclusion"],
                       elapsed_s=seconds(job["started_at"], job["completed_at"]))
            path = files.get(name.replace("?", ""))
            if path:
                row.update(cargo(archive.read(path).decode(errors="replace")))
            elif job["conclusion"] != "cancelled":
                raise ValueError(f"Missing job log for {name}")
            rows.append(row)
    return dict(run=run["id"], attempt=run["run_attempt"], workflow=run["name"],
                commit=run["head_sha"], result=run["conclusion"],
                first_failure_s=seconds(start, min(red)) if red else None,
                jobs_done_s=max((seconds(start, j["completed_at"]) for j in active), default=None),
                runner_s=sum(row["elapsed_s"] for row in rows), jobs=rows)


def read(number, directory):
    """Read all attempts. A partial rerun has its own jobs and log archive."""
    def get(path, name):
        if directory:
            return (directory / name).read_bytes()
        return subprocess.check_output(["gh", "api", f"repos/{{owner}}/{{repo}}/actions/runs/{number}{path}"])

    latest = json.loads(get("", f"{number}.json"))
    for attempt in range(1, latest["run_attempt"] + 1):
        path = f"/attempts/{attempt}"
        stem, run = str(number), latest
        if attempt != latest["run_attempt"]:
            stem = f"{number}-{attempt}"
            run = json.loads(get(path, stem + ".json"))
        if run["id"] != number or run["run_attempt"] != attempt:
            raise ValueError(f"Expected run {number}, attempt {attempt}")
        jobs = json.loads(get(path + "/jobs?per_page=100", stem + ".jobs"))
        yield report(run, jobs, get(path + "/logs", stem + ".zip"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", nargs="+", type=int, help="CI and any related cache run IDs")
    parser.add_argument("--offline", type=Path, help="directory with ID.json, ID.jobs and ID.zip")
    args = parser.parse_args()
    runs = [row for n in dict.fromkeys(args.run) for row in read(n, args.offline)]
    print(json.dumps(dict(runs=runs, total_runner_s=sum(r["runner_s"] for r in runs)), indent=2))


if __name__ == "__main__":
    main()
