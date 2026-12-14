use chrono::{DateTime, Datelike, Utc};
use serde_json::{json, Value};
use std::{env, error::Error, fs};

const USER: &str = "sandeep-miriyala";
const START: &str = "<!--STATS:START-->";
const END: &str = "<!--STATS:END-->";

#[derive(Clone)]
struct Year { year: i32, commits: u64, prs: u64, issues: u64, all: u64 }

fn query(token: &str, q: &str, vars: Value) -> Result<Value, Box<dyn Error>> {
    let body: Value = ureq::post("https://api.github.com/graphql")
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
    years.into_iter().filter(|y| y.all > 0 || y.commits > 0).collect()
}

fn svg(rows: &[Year]) -> String {
    let height = 40 + 34 * rows.len();
    let peak = rows.iter().map(|r| r.commits).max().unwrap_or(1).max(1) as f64;
    let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="{height}" viewBox="0 0 800 {height}" font-family="Segoe UI, sans-serif" font-size="14"><rect width="800" height="{height}" rx="12" fill="#17143a"/>"##);
    for (i, r) in rows.iter().enumerate() {
        let (y, w) = (20 + 34 * i, 620.0 * r.commits as f64 / peak);
        s += &format!(r##"<text x="24" y="{}" fill="#c9c6ee">{}</text><rect x="80" y="{y}" width="{w:.1}" height="22" rx="4" fill="#f2a900"/><text x="{:.1}" y="{}" fill="#ffffff">{} commits</text>"##,
            y + 16, r.year, 90.0 + w, y + 16, r.commits);
    }
    s + "</svg>"
}

fn readme(old: &str, rows: &[Year]) -> Result<String, Box<dyn Error>> {
    let (head, rest) = old.split_once(START).ok_or("STATS start marker missing")?;
    let (_, tail) = rest.split_once(END).ok_or("STATS end marker missing")?;
    let total: u64 = rows.iter().map(|r| r.commits).sum();
    let mut t = format!("\n<img src=\"dashboard.svg\" alt=\"Commits per year\" width=\"100%\">\n\n**{total}** commits in total\n\n| Year | Commits | Pull requests | Issues | All contributions |\n| --- | ---: | ---: | ---: | ---: |\n");
    for r in rows {
        t += &format!("| {} | {} | {} | {} | {} |\n", r.year, r.commits, r.prs, r.issues, r.all);
    }
    Ok(format!("{head}{START}{t}{END}{tail}"))
}

fn main() -> Result<(), Box<dyn Error>> {
    let token = env::var("STATS_TOKEN").ok().filter(|t| !t.is_empty()).ok_or("Add the STATS_TOKEN secret")?;
    let user = query(&token, "query($l:String!){user(login:$l){createdAt}}", json!({ "l": USER }))?;
    let joined: DateTime<Utc> = user["createdAt"].as_str().ok_or("no join date")?.parse()?;
    let now = Utc::now();

    let q = "query($l:String!,$f:DateTime!,$t:DateTime!){user(login:$l){contributionsCollection(from:$f,to:$t){totalCommitContributions totalPullRequestContributions totalIssueContributions contributionCalendar{totalContributions}}}}";
    let mut years = Vec::new();
    for year in (joined.year()..=now.year()).rev() {
        let u = query(&token, q, json!({ "l": USER, "f": format!("{year}-01-01T00:00:00Z"), "t": format!("{year}-12-31T23:59:59Z") }))?;
        let c = &u["contributionsCollection"];
        let n = |v: &Value| v.as_u64().ok_or("unexpected API response");
        years.push(Year {
            year,
            commits: n(&c["totalCommitContributions"])?,
            prs: n(&c["totalPullRequestContributions"])?,
            issues: n(&c["totalIssueContributions"])?,
            all: n(&c["contributionCalendar"]["totalContributions"])?,
        });
    }

    let rows = active(years);
    if rows.is_empty() {
        return Err("GitHub returned no activity; keeping the old files".into());
    }
    let stats = json!({
        "since": joined.year(),
        "updated": now.format("%d %B %Y").to_string(),
        "years": rows.iter().map(|r| json!({ "year": r.year, "commits": r.commits })).collect::<Vec<_>>(),
    });
    let new_readme = readme(&fs::read_to_string("README.md")?, &rows)?;
    fs::write("README.md", new_readme)?;
    fs::write("dashboard.svg", svg(&rows))?;
    fs::write("stats.json", stats.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_zero_years_and_updates_readme() {
        let y = |year, commits| Year { year, commits, prs: 0, issues: 0, all: commits };
        let rows = active(vec![y(2026, 974), y(2024, 0), y(2014, 2)]);
        assert_eq!(rows.len(), 2);
        let out = readme("a<!--STATS:START-->old<!--STATS:END-->b", &rows).unwrap();
        assert!(out.contains("**976**") && !out.contains("2024") && !out.contains("old"));
        assert!(svg(&rows).ends_with("</svg>"));
    }
}
