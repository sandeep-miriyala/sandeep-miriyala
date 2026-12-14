use chrono::{DateTime, Datelike, Utc};
use serde_json::{json, Value};
use std::{env, error::Error, fs};
use ureq::Agent;

const USER: &str = "sandeep-miriyala";
const SITE_URL: &str = "https://sites.google.com/view/sandeepmiriyala";
const START: &str = "<!--STATS:START-->";
const END: &str = "<!--STATS:END-->";

#[derive(Clone, Debug, PartialEq)]
struct Year {
    year: i32,
    commits: u64,
    prs: u64,
    issues: u64,
    all: u64,
}

fn query(agent: &Agent, token: &str, q: &str, vars: Value) -> Result<Value, Box<dyn Error>> {
    let body: Value = agent
        .post("https://api.github.com/graphql")
        .set("Authorization", &format!("bearer {token}"))
        .set("User-Agent", "profile-stats")
        .send_json(json!({ "query": q, "variables": vars }))?
        .into_json()?;

    if let Some(e) = body.get("errors") {
        return Err(e.to_string().into());
    }
    Ok(body["data"]["user"].clone())
}

/// Years with no activity are left out.
fn active(years: Vec<Year>) -> Vec<Year> {
    years
        .into_iter()
        .filter(|y| y.all > 0 || y.commits > 0)
        .collect()
}

/// Formats integers with thousand separators (e.g., 1679 -> "1,679").
fn fmt_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn svg(rows: &[Year]) -> String {
    let height = 44 + 36 * rows.len();
    let peak = rows.iter().map(|r| r.commits).max().unwrap_or(1).max(1) as f64;
    let max_bar_w = 550.0; // Leaves ample room on the right for "X,XXX commits" labels

    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="{height}" viewBox="0 0 800 {height}" font-family="-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif" font-size="14">
  <rect width="800" height="{height}" rx="12" fill="#17143a"/>"##
    );

    for (i, r) in rows.iter().enumerate() {
        let y = 22 + 36 * i;
        let raw_w = max_bar_w * r.commits as f64 / peak;
        let bar_w = if r.commits > 0 { raw_w.max(6.0) } else { 3.0 };
        let bar_fill = if r.commits > 0 { "#f2a900" } else { "#4c4688" };
        let label_x = 92.0 + bar_w;

        s += &format!(
            r##"
  <text x="24" y="{ty}" fill="#c9c6ee" font-weight="600">{year}</text>
  <rect x="80" y="{y}" width="{max_bar_w:.0}" height="22" rx="4" fill="#231f52"/>
  <rect x="80" y="{y}" width="{bar_w:.1}" height="22" rx="4" fill="{bar_fill}"/>
  <text x="{label_x:.1}" y="{ty}" fill="#ffffff" font-size="13">{commits} commits</text>"##,
            ty = y + 16,
            year = r.year,
            commits = fmt_num(r.commits),
        );
    }

    s + "\n</svg>\n"
}

fn readme(old: &str, rows: &[Year]) -> String {
    let total_commits: u64 = rows.iter().map(|r| r.commits).sum();
    let total_all: u64 = rows.iter().map(|r| r.all).sum();

    let mut t = format!(
        "\n<img src=\"dashboard.svg\" alt=\"Commits per year\" width=\"100%\">\n\n\
        **{}** commits · **{}** total contributions across active years · [View Live Portfolio]({SITE_URL})\n\n\
        <details>\n<summary><b>📅 View year-by-year breakdown</b></summary>\n<br>\n\n\
        | Year | Commits | Pull requests | Issues | All contributions |\n\
        | :--- | ---: | ---: | ---: | ---: |\n",
        fmt_num(total_commits),
        fmt_num(total_all),
    );

    for r in rows {
        t += &format!(
            "| **{}** | {} | {} | {} | {} |\n",
            r.year,
            fmt_num(r.commits),
            fmt_num(r.prs),
            fmt_num(r.issues),
            fmt_num(r.all)
        );
    }
    t += "\n</details>\n";

    if let Some((head, rest)) = old.split_once(START) {
        if let Some((_, tail)) = rest.split_once(END) {
            return format!("{head}{START}{t}{END}{tail}");
        }
    }

    // Fallback: appends the section cleanly if markers are ever missing from README.md
    format!(
        "{}\n\n---\n\n## 📊 GitHub Activity\n\n{START}{t}{END}\n",
        old.trim_end()
    )
}

fn fetch_all_years(
    agent: &Agent,
    token: &str,
    start_year: i32,
    end_year: i32,
) -> Result<Vec<Year>, Box<dyn Error>> {
    // Batch all years into a single GraphQL request using aliases
    let mut fields = String::new();
    for year in (start_year..=end_year).rev() {
        fields += &format!(
            r#"y{year}: contributionsCollection(from: "{year}-01-01T00:00:00Z", to: "{year}-12-31T23:59:59Z") {{
                totalCommitContributions
                totalPullRequestContributions
                totalIssueContributions
                contributionCalendar {{ totalContributions }}
            }} "#
        );
    }

    let q = format!("query($l:String!){{ user(login:$l) {{ {fields} }} }}");
    let u = query(agent, token, &q, json!({ "l": USER }))?;
    let n = |v: &Value| v.as_u64().ok_or("unexpected API response");

    let mut years = Vec::new();
    for year in (start_year..=end_year).rev() {
        let c = &u[format!("y{year}")];
        years.push(Year {
            year,
            commits: n(&c["totalCommitContributions"])?,
            prs: n(&c["totalPullRequestContributions"])?,
            issues: n(&c["totalIssueContributions"])?,
            all: n(&c["contributionCalendar"]["totalContributions"])?,
        });
    }
    Ok(years)
}

fn main() -> Result<(), Box<dyn Error>> {
    let token = env::var("STATS_TOKEN")
        .ok()
        .filter(|t| !t.is_empty())
        .ok_or("Add the STATS_TOKEN secret")?;

    let agent = Agent::new();
    let user = query(
        &agent,
        &token,
        "query($l:String!){user(login:$l){createdAt}}",
        json!({ "l": USER }),
    )?;
    let joined: DateTime<Utc> = user["createdAt"]
        .as_str()
        .ok_or("no join date")?
        .parse()?;
    let now = Utc::now();

    let years = fetch_all_years(&agent, &token, joined.year(), now.year())?;
    let rows = active(years);
    if rows.is_empty() {
        return Err("GitHub returned no activity; keeping the old files".into());
    }

    let stats = json!({
        "user": USER,
        "portfolio": SITE_URL,
        "since": joined.year(),
        "updated": now.format("%d %B %Y").to_string(),
        "totalCommits": rows.iter().map(|r| r.commits).sum::<u64>(),
        "totalContributions": rows.iter().map(|r| r.all).sum::<u64>(),
        "years": rows.iter().map(|r| json!({
            "year": r.year,
            "commits": r.commits,
            "prs": r.prs,
            "issues": r.issues,
            "all": r.all
        })).collect::<Vec<_>>(),
    });

    let new_readme = readme(&fs::read_to_string("README.md")?, &rows);
    fs::write("dashboard.svg", svg(&rows))?;
    fs::write("stats.json", serde_json::to_string_pretty(&stats)?)?;
    fs::write("README.md", new_readme)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_with_commas() {
        assert_eq!(fmt_num(0), "0");
        assert_eq!(fmt_num(979), "979");
        assert_eq!(fmt_num(1679), "1,679");
        assert_eq!(fmt_num(1000000), "1,000,000");
    }

    #[test]
    fn skips_zero_years_and_updates_readme() {
        let y = |year, commits| Year { year, commits, prs: 0, issues: 0, all: commits };
        let rows = active(vec![y(2026, 974), y(2024, 0), y(2014, 2)]);
        assert_eq!(rows.len(), 2);

        let out = readme("a<!--STATS:START-->old<!--STATS:END-->b", &rows);
        assert!(out.contains("**976**") && !out.contains("2024") && !out.contains("old"));

        let fallback = readme("# Header", &rows);
        assert!(fallback.contains(START) && fallback.contains(END));
        assert!(svg(&rows).trim().ends_with("</svg>"));
    }
}