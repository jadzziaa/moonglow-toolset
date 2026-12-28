"""Run the workflow decisions offline with recorded shapes and a stub Actions API."""

import io
import json
import os
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path

import yaml

import report


WORKFLOWS = Path(__file__).resolve().parents[2] / ".github/workflows"
CI = yaml.safe_load((WORKFLOWS / "ci.yml").read_text())
CACHE = yaml.safe_load((WORKFLOWS / "cache.yml").read_text())


def decide(step, response, error=0):
    with tempfile.TemporaryDirectory() as folder:
        output = Path(folder) / "outputs"
        output.touch()
        env = dict(os.environ, GITHUB_OUTPUT=str(output), GITHUB_SHA="abc",
                   GITHUB_REPOSITORY="repo/name", GITHUB_RUN_ID="42", RUN="7", ATTEMPT="1",
                   RESPONSE=json.dumps(response), ERROR=str(error))
        script = 'gh() { echo "$RESPONSE"; return "$ERROR"; }\n' + step["run"]
        subprocess.run(["bash", "-eo", "pipefail", "-c", script], env=env,
                       stdout=subprocess.PIPE, check=True)
        return output.read_text().strip()


class Decisions(unittest.TestCase):
    def test_only_successful_push_ci_for_this_commit_can_skip_verification(self):
        step = CI["jobs"]["tested"]["steps"][0]
        run = dict(id=7, path=".github/workflows/ci.yml", head_sha="abc", event="push",
                   head_repository={"full_name": "repo/name"}, conclusion="success")

        def check(error=0, **changes):
            return decide(step, {"workflow_runs": [dict(run, **changes)]}, error)

        self.assertEqual(check(), "already=true")
        for change in (dict(event="pull_request"), dict(path=".github/workflows/cache.yml"),
                       dict(id=42), dict(head_sha="other"), dict(conclusion="failure"),
                       dict(head_repository={"full_name": "fork/name"}), dict(error=1)):
            with self.subTest(change=change):
                self.assertEqual(check(**change), "")

    def test_full_ci_and_partial_attempts_never_trigger_another_build(self):
        step = CACHE["jobs"]["promotion"]["steps"][0]
        lookup = dict(name="Tested already?", conclusion="success")
        skipped = [dict(name=f"{kind} (${{{{ matrix.os }}}})", conclusion="skipped")
                   for kind in ("Test", "Lint")]

        def reused(jobs):
            return decide(step, dict(jobs=jobs, total_count=len(jobs)))

        self.assertEqual(reused([lookup, *skipped]), "reused=true")
        self.assertEqual(reused([lookup, skipped[0]]), "reused=false")
        self.assertEqual(reused([lookup, skipped[0], skipped[0]]), "reused=false")
        full = [dict(name=f"{kind} ({os})", conclusion="success") for kind in ("Test", "Lint")
                for os in CI["jobs"]["test"]["strategy"]["matrix"]["os"]]
        self.assertEqual(reused([lookup, *full]), "reused=false")

    def test_cache_and_ci_build_the_same_graphs(self):
        self.assertEqual(CI["env"], CACHE["env"])
        for key in ("lint", "test"):
            job, fill = CI["jobs"][key], CACHE["jobs"][key]
            self.assertEqual(job["strategy"], fill["strategy"])
            self.assertEqual(job["runs-on"], fill["runs-on"])
            self.assertEqual(job.get("env"), fill.get("env"))
            if key == "test":
                python = next(s for s in job["steps"] if s.get("uses", "").startswith("actions/setup-python@"))
                setup = next(s for s in fill["steps"] if s.get("uses") == python["uses"])
                self.assertEqual(python["with"], setup["with"])
                self.assertLess(fill["steps"].index(setup), len(fill["steps"]) - 1)
            self.assertEqual(fill["needs"], "promotion")
            self.assertEqual(fill["if"], "needs.promotion.outputs.reused == 'true'")
            build = "Clippy" if key == "lint" else "Build the tests"
            command = next(s["run"] for s in job["steps"] if s.get("name") == build)
            self.assertIn(command, fill["steps"][-1]["run"])
            actions = [s for s in fill["steps"] if s.get("uses", "").startswith("Swatinem/")]
            self.assertEqual(actions[0]["with"], {"lookup-only": "true", "save-if": "false"})
            self.assertEqual(actions[1]["if"], "steps.lookup.outputs.cache-hit != 'true'")
            self.assertEqual(fill["steps"][-1]["if"], "steps.restore.outputs.cache-hit == 'false'")


class Report(unittest.TestCase):
    def test_partial_hit_is_not_a_measure_of_packages_reused(self):
        log = """2026-12-10T00:00:00Z Cache Key:
2026-12-10T00:00:00Z     new
2026-12-10T00:00:01Z ... Restoring cache ...
2026-12-10T00:00:03Z Restored from cache key "old" full match: false.
2026-12-10T00:00:06Z \033[92m   Compiling\033[0m one v1.0.0
2026-12-10T00:00:07Z Checking two v2.0.0
2026-12-10T00:00:08Z ... Saving cache ...
2026-12-10T00:00:12Z Sent 10 of 10 (100.0%), 1.0 MBs/sec"""
        self.assertEqual(report.cargo(log.replace("\n", "\r\n")),
                         dict(requested="new", matched="old", cache="partial",
                              compiled=1, checked=1, restore_s=2, save_s=4))

    def test_time_to_first_failure_is_separate_from_wall_and_runner_time(self):
        def at(n):
            return f"2026-12-10T00:00:{n:02d}Z"

        run = dict(id=1, run_attempt=1, name="CI", status="completed", conclusion="failure",
                   head_sha="abc", run_started_at=at(0))
        jobs = [dict(name="Test", started_at=at(2), completed_at=at(7), conclusion="failure"),
                dict(name="Lint", started_at=at(3), completed_at=at(12), conclusion="success"),
                dict(name="Unused", conclusion="skipped")]
        data = io.BytesIO()
        with zipfile.ZipFile(data, "w") as archive:
            archive.writestr("0_Test.txt", "time Compiling one v1.0")
            archive.writestr("Test/1_Build.txt", "time Compiling one v1.0")
            archive.writestr("1_Lint.txt", 'time Found cache key "key" full match: true.')
        stats = report.report(run, dict(jobs=jobs, total_count=3), data.getvalue())
        self.assertEqual((stats["first_failure_s"], stats["jobs_done_s"], stats["runner_s"]),
                         (7, 12, 14))
        self.assertEqual(stats["jobs"][0]["compiled"], 1)
        self.assertEqual(stats["jobs"][1]["cache"], "exact")
        self.assertNotIn("restore_s", stats["jobs"][1])

        # A retry of just the failed job adds its own cost, even on a green run.
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for stem, attempt, batch in [("1-1", 1, jobs), ("1", 2, [dict(jobs[0], conclusion="success")])]:
                (root / f"{stem}.json").write_text(json.dumps(dict(
                    run, run_attempt=attempt, conclusion=batch[0]["conclusion"])))
                (root / f"{stem}.jobs").write_text(json.dumps(dict(
                    jobs=[dict(j, run_attempt=attempt) for j in batch], total_count=len(batch))))
                (root / f"{stem}.zip").write_bytes(data.getvalue())
            attempts = list(report.read(1, root))
            self.assertEqual([r["first_failure_s"] for r in attempts], [7, None])
            self.assertEqual([r["runner_s"] for r in attempts], [14, 5])
