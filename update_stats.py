import json, os, re, urllib.request
from datetime import datetime, timezone

USER = "sandeep-miriyala"
TOKEN = os.environ.get("STATS_TOKEN")


def query(q, **variables):
    req = urllib.request.Request(
        "https://api.github.com/graphql",
        data=json.dumps({"query": q, "variables": variables}).encode(),
        headers={"Authorization": f"bearer {TOKEN}"},
    )
    with urllib.request.urlopen(req, timeout=30) as r:
        body = json.load(r)
    if body.get("errors"):
        raise SystemExit(body["errors"])
    return body["data"]["user"]


YEAR_QUERY = """
query($login: String!, $from: DateTime!, $to: DateTime!) {
  user(login: $login) {
    contributionsCollection(from: $from, to: $to) {
      totalCommitContributions
      totalPullRequestContributions
      totalIssueContributions
      contributionCalendar { totalContributions }
    }
  }
}"""


def dashboard(rows, totals, joined, year):
    tiles = [(f"Commits in {year}", rows[0][1]), ("Total commits", totals[0]),
             ("Pull requests", totals[1]), ("All contributions", totals[3])]
    height = 200 + 26 * len(rows)
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="800" height="{height}" viewBox="0 0 800 {height}" font-family="Segoe UI, Arial, sans-serif">',
           f'<rect width="800" height="{height}" rx="10" fill="#0d1117"/>']
    for i, (label, value) in enumerate(tiles):
        x = 20 + i * 193
        out.append(f'<rect x="{x}" y="20" width="181" height="90" rx="8" fill="#161b22"/>')
        out.append(f'<text x="{x + 90}" y="62" text-anchor="middle" font-size="30" font-weight="bold" fill="#58a6ff">{value:,}</text>')
        out.append(f'<text x="{x + 90}" y="92" text-anchor="middle" font-size="13" fill="#c9d1d9">{label}</text>')
    out.append(f'<text x="20" y="150" font-size="16" fill="#ffffff">Commits per year (on GitHub since {joined:%d %b %Y})</text>')
    peak = max(r[1] for r in rows) or 1
    for i, row in enumerate(rows):
        y = 170 + 26 * i
        width = 640 * row[1] / peak
        out.append(f'<text x="20" y="{y + 13}" font-size="13" fill="#8b949e">{row[0]}</text>')
        out.append(f'<rect x="70" y="{y}" width="{width:.1f}" height="17" rx="3" fill="#1f6feb"/>')
        out.append(f'<text x="{78 + width:.1f}" y="{y + 13}" font-size="13" fill="#c9d1d9">{row[1]:,}</text>')
    out.append("</svg>")
    return "\n".join(out)


def main():
    if not TOKEN:
        raise SystemExit("Add the STATS_TOKEN secret first.")

    created = query("query($login: String!) { user(login: $login) { createdAt } }", login=USER)["createdAt"]
    joined = datetime.fromisoformat(created.replace("Z", "+00:00"))
    now = datetime.now(timezone.utc)

    rows = []
    for year in range(now.year, joined.year - 1, -1):
        c = query(
            YEAR_QUERY,
            login=USER,
            **{"from": f"{year}-01-01T00:00:00Z", "to": f"{year}-12-31T23:59:59Z"},
        )["contributionsCollection"]
        rows.append((
            year,
            c["totalCommitContributions"],
            c["totalPullRequestContributions"],
            c["totalIssueContributions"],
            c["contributionCalendar"]["totalContributions"],
        ))

    totals = [sum(r[i] for r in rows) for i in range(1, 5)]
    with open("dashboard.svg", "w", encoding="utf-8") as f:
        f.write(dashboard(rows, totals, joined, now.year))

    lines = [
        '<p align="center"><img src="dashboard.svg" alt="GitHub activity dashboard" width="100%"></p>',
        "",
        f"On GitHub since **{joined:%d %B %Y}** · **{rows[0][1]:,}** commits in {now.year} · **{totals[0]:,}** commits in total",
        "",
        "| Year | Commits | Pull requests | Issues | All contributions |",
        "| --- | ---: | ---: | ---: | ---: |",
        *[f"| {r[0]} | " + " | ".join(f"{n:,}" for n in r[1:]) + " |" for r in rows],
        "| **Total** | " + " | ".join(f"**{n:,}**" for n in totals) + " |",
        "",
        f"<sub>Updated {now:%d %B %Y}</sub>",
    ]

    with open("README.md", encoding="utf-8") as f:
        readme = f.read()
    block = "<!--STATS:START-->\n" + "\n".join(lines) + "\n<!--STATS:END-->"
    readme, found = re.subn(r"<!--STATS:START-->.*?<!--STATS:END-->", lambda _: block, readme, flags=re.S)
    if not found:
        raise SystemExit("STATS markers are missing from README.md")
    with open("README.md", "w", encoding="utf-8") as f:
        f.write(readme)


if __name__ == "__main__":
    main()
