//! Core: internal training tracks per team.
#[derive(Debug, Clone)]
pub struct Track { pub team: String, pub course: String, pub enrolled: f64, pub completed: f64, pub hours: f64, pub due_days: f64 }
#[derive(Debug, Clone)]
pub struct Item { pub name: String, pub detail: String, pub score: f64, pub status: String }
#[derive(Debug, Clone)]
pub struct Result_ { pub m1: f64, pub m2: f64, pub m3: f64, pub m4: f64, pub items: Vec<Item> }

pub fn analyze(tracks: &[Track]) -> Result<Result_, String> {
    if tracks.is_empty() { return Err("no tracks".into()); }
    let mut enrolled = 0.0; let mut completed = 0.0; let mut hours = 0.0; let mut at_risk = 0.0;
    let mut items = Vec::new();
    for t in tracks {
        if t.enrolled <= 0.0 || t.completed < 0.0 || t.completed > t.enrolled || t.hours < 0.0 {
            return Err(format!("invalid track {}", t.team));
        }
        enrolled += t.enrolled; completed += t.completed; hours += t.hours * t.enrolled;
        let pct = t.completed / t.enrolled * 100.0;
        let remaining = t.enrolled - t.completed;
        let status = if pct >= 100.0 { "ok" } else if t.due_days <= 5.0 && pct < 70.0 { "alert" } else if pct < 70.0 || t.due_days <= 7.0 { "warn" } else { "ok" };
        if status != "ok" { at_risk += 1.0; }
        let action = if remaining == 0.0 { "issue certificates".to_string() }
            else if status == "alert" { format!("escalate: {} people left, {}d to deadline", remaining as i64, t.due_days as i64) }
            else { format!("remind {} people, {}d to deadline", remaining as i64, t.due_days as i64) };
        items.push(Item {
            name: format!("{} — {}", t.team, t.course),
            detail: format!("{}/{} completed ({:.1}%), {}h per person; next: {}", t.completed as i64, t.enrolled as i64, pct, t.hours, action),
            score: (pct * 10.0).round() / 10.0,
            status: status.to_string(),
        });
    }
    items.sort_by(|x, y| x.score.partial_cmp(&y.score).unwrap());
    Ok(Result_ { m1: tracks.len() as f64, m2: (completed / enrolled * 1000.0).round() / 10.0, m3: hours, m4: at_risk, items })
}

pub fn demo_tracks() -> Vec<Track> {
    let mk = |team: &str, course: &str, enrolled: f64, completed: f64, hours: f64, due_days: f64| Track {
        team: team.into(), course: course.into(), enrolled, completed, hours, due_days };
    vec![
        mk("Support", "Customer Care Basics", 24.0, 21.0, 6.0, 12.0),
        mk("Sales", "Product Playbook", 18.0, 9.0, 8.0, 4.0),
        mk("Operations", "Workplace Safety", 32.0, 30.0, 4.0, 20.0),
        mk("Engineering", "Secure Coding", 15.0, 6.0, 10.0, 3.0),
        mk("People", "Inclusive Hiring", 10.0, 10.0, 3.0, 30.0),
    ]
}
pub fn demo_json() -> &'static str { DEMO_JSON }
pub const DEMO_JSON: &str = r#"{"tracks":[{"team":"Support","course":"Customer Care Basics","enrolled":24,"completed":21,"hours":6,"due_days":12},{"team":"Sales","course":"Product Playbook","enrolled":18,"completed":9,"hours":8,"due_days":4},{"team":"Operations","course":"Workplace Safety","enrolled":32,"completed":30,"hours":4,"due_days":20},{"team":"Engineering","course":"Secure Coding","enrolled":15,"completed":6,"hours":10,"due_days":3},{"team":"People","course":"Inclusive Hiring","enrolled":10,"completed":10,"hours":3,"due_days":30}]}"#;
