"""Provision missing GitHub controls using the owner's gh session. Dry-run by default."""
import argparse
import json
import subprocess
import sys

REPO = "repos/Infinifar/Wakey"
ENVIRONMENTS = ("android-signing", "fnos-signing", "aur-publish", "github-release")
NAME = "Wakey main integrity"


def api(route, method="GET", data=None):
    args = ["gh", "api", "--hostname", "github.com", "--method", method, route]
    if data is not None:
        args.extend(["--input", "-"])
    result = subprocess.run(args, input=json.dumps(data) if data is not None else None,
                            text=True, stdout=subprocess.PIPE, check=True)
    return json.loads(result.stdout) if result.stdout else {}


def configure(apply):
    owner = api("user")
    if owner["login"] != "Infinifar":
        sys.exit("Select Infinifar in gh. No repository changes made.")
    if not api(REPO)["permissions"].get("admin"):
        sys.exit("Infinifar needs repository administration access.")
    rules = api(REPO + "/rulesets?per_page=100")
    existing = {e["name"] for e in api(REPO + "/environments?per_page=100")["environments"]}
    if not any(rule["name"] == NAME for rule in rules):
        print("Create a main ruleset blocking deletion and non-fast-forward changes")
        if apply:
            api(REPO + "/rulesets", "POST", {
                "name": NAME, "target": "branch", "enforcement": "active",
                "conditions": {"ref_name": {"include": ["refs/heads/main"], "exclude": []}},
                "rules": [{"type": "deletion"}, {"type": "non_fast_forward"}],
            })
    for name in ENVIRONMENTS:
        url = f"{REPO}/environments/{name}"
        if name in existing:
            print(f"Preserving existing environment {name}")
            continue
        print(f"Create {name} with owner approval for main only")
        if apply:
            api(url, "PUT", {
                "reviewers": [{"type": "User", "id": owner["id"]}],
                "prevent_self_review": False, "can_admins_bypass": False,
                "deployment_branch_policy": {"protected_branches": False, "custom_branch_policies": True},
            })
            api(url + "/deployment-branch-policies", "POST", {"name": "main", "type": "branch"})
    if not apply:
        return
    verified = {r["type"] for r in api(REPO + "/rules/branches/main")}
    if not {"deletion", "non_fast_forward"} <= verified:
        sys.exit("Review main branch rules. The expected protections were not found.")
    for name in ENVIRONMENTS:
        url = f"{REPO}/environments/{name}"
        environment = api(url)
        protections = environment["protection_rules"]
        policies = api(url + "/deployment-branch-policies")["branch_policies"]
        if not (any(p["type"] == "required_reviewers" for p in protections)
                and len(policies) == 1 and policies[0]["name"] == "main"
                and policies[0]["type"] == "branch"):
            sys.exit(f"Review {name} manually. Existing settings were preserved.")
    print("Verified main rules and deployment gates. Configure environment secrets separately.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true", help="create missing controls and verify")
    configure(parser.parse_args().apply)
