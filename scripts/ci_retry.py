"""Retry only a verified transient failure of unprivileged CI on current main."""
import json
import os
from pathlib import Path
import subprocess

REPO = "Infinifar/Wakey"
TRANSIENT = ("not acquired by runner", "capacity constraints", "lost communication with the server",
             "connection timed out", "temporary failure in name resolution", "http 503", "http 502",
             "http 504", "connection reset by peer")


def eligible(run, head):
    return (run["path"] == ".github/workflows/ci.yml" and run["event"] == "push"
            and run["head_repository"]["full_name"] == REPO and run["head_branch"] == "main"
            and run["head_sha"] == head and run["run_attempt"] < 3
            and run["conclusion"] in ("failure", "cancelled"))


def transient(job, annotations):
    if job["conclusion"] not in ("failure", "cancelled", "timed_out"):
        return False
    reasons = [entry.get("message", "").lower() for entry in annotations]
    if job["conclusion"] == "cancelled":
        return not job.get("steps") and any("not acquired by runner" in r for r in reasons)
    return any(term in reason for term in TRANSIENT for reason in reasons)


def api(path):
    result = subprocess.check_output(["gh", "api", f"repos/{REPO}/{path}"])
    return json.loads(result)


def main():
    run = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())["workflow_run"]
    if not eligible(run, api("commits/main")["sha"]):
        print("Not an eligible current main run.")
        return
    run_id = int(run["id"])
    attempt = int(run["run_attempt"])
    jobs = api(f"actions/runs/{run_id}/attempts/{attempt}/jobs?per_page=100")["jobs"]
    for job in jobs:
        if job["conclusion"] not in ("cancelled", "failure", "timed_out"):
            continue
        job_id = int(job["id"])
        if not transient(job, api(f"check-runs/{job_id}/annotations")):
            continue
        current = api(f"actions/runs/{run_id}")
        if current["run_attempt"] != attempt or not eligible(current, api("commits/main")["sha"]):
            return
        print(f"Transient infrastructure failure in job {job_id}, retry {attempt} of 2")
        subprocess.run(["gh", "api", "--method", "POST",
                        f"repos/{REPO}/actions/jobs/{job_id}/rerun"], check=True)
        return  # A rerun also schedules dependent jobs. Never post a second request.
    print("No infrastructure failure identified. Investigate the check result.")


if __name__ == "__main__":
    main()
