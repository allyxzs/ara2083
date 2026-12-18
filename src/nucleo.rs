
//! Evidence scoring for cryonics / life-extension claims. Educational only.
#[derive(Debug, Clone)]
pub struct Claim { pub name: String, pub kind: String, pub design: String, pub sample: f64,
    pub peer_reviewed: bool, pub replicated: bool, pub human: bool, pub conflict: bool,
    pub claimed_effect_pct: f64 }
#[derive(Debug, Clone)]
pub struct Scored { pub name: String, pub score: f64, pub grade: String, pub detail: String,
    pub flags: Vec<String> }
#[derive(Debug, Clone)]
pub struct Summary { pub items: Vec<Scored>, pub mean_score: f64, pub strongest: String,
    pub speculative: usize, pub count: usize }

pub fn design_base(design: &str) -> Option<f64> {
    match design { "rct" => Some(55.0), "cohort" => Some(40.0), "animal" => Some(22.0),
        "in_vitro" => Some(12.0), "anecdote" => Some(5.0), "none" => Some(2.0), _ => None }
}
pub fn grade_of(score: f64) -> &'static str {
    if score >= 75.0 { "strong" } else if score >= 50.0 { "moderate" }
    else if score >= 30.0 { "weak" } else { "speculative" }
}
pub fn score_claim(c: &Claim) -> Result<Scored, String> {
    let base = design_base(&c.design).ok_or_else(|| format!("unknown design {}", c.design))?;
    if c.name.trim().is_empty() { return Err("empty name".into()); }
    if c.sample < 0.0 || c.claimed_effect_pct < 0.0 { return Err("negative values".into()); }
    let mut s = base;
    if c.peer_reviewed { s += 15.0; }
    if c.replicated { s += 15.0; }
    if c.human { s += 10.0; }
    s += if c.sample >= 1000.0 { 10.0 } else if c.sample >= 200.0 { 7.0 }
         else if c.sample >= 50.0 { 4.0 } else if c.sample >= 10.0 { 2.0 } else { 0.0 };
    if c.conflict { s -= 12.0; }
    if c.kind == "cryonics" && (c.design == "none" || c.design == "anecdote") { s = s.min(15.0); }
    s = s.clamp(0.0, 97.0);
    let mut flags: Vec<String> = Vec::new();
    if !c.human { flags.push("no_human_data".into()); }
    if c.design == "animal" { flags.push("animal_only".into()); }
    if !c.peer_reviewed { flags.push("not_peer_reviewed".into()); }
    if !c.replicated { flags.push("not_replicated".into()); }
    if c.sample < 50.0 { flags.push("small_sample".into()); }
    if c.conflict { flags.push("conflict_of_interest".into()); }
    if c.claimed_effect_pct > 50.0 && s < 50.0 { flags.push("huge_claim_weak_proof".into()); }
    if c.kind == "cryonics" { flags.push("revival_unproven".into()); }
    if !c.human { flags.push("ask_for_rct".into()); }
    if !c.replicated { flags.push("wait_replication".into()); }
    flags.push("check_registry".into());
    flags.push("consult_clinician".into());
    Ok(Scored { name: c.name.clone(), score: s, grade: grade_of(s).into(),
        detail: format!("{} · design {} · sample {:.0} · claimed effect {:.0}%", c.kind, c.design, c.sample, c.claimed_effect_pct),
        flags })
}
pub fn assess(claims: &[Claim]) -> Result<Summary, String> {
    if claims.is_empty() { return Err("no claims".into()); }
    let mut items: Vec<Scored> = claims.iter().map(score_claim).collect::<Result<_, _>>()?;
    items.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap());
    let mean = items.iter().map(|i| i.score).sum::<f64>() / items.len() as f64;
    Ok(Summary { strongest: items[0].name.clone(),
        speculative: items.iter().filter(|i| i.grade == "speculative").count(),
        count: items.len(), mean_score: mean, items })
}
pub fn demo_claims() -> Vec<Claim> {
    let mk = |name: &str, kind: &str, design: &str, sample: f64, pr: bool, rp: bool, hu: bool, cf: bool, eff: f64| Claim {
        name: name.into(), kind: kind.into(), design: design.into(), sample,
        peer_reviewed: pr, replicated: rp, human: hu, conflict: cf, claimed_effect_pct: eff };
    vec![
        mk("CryoPreserve Plus revival promise","cryonics","none",0.0,false,false,false,true,100.0),
        mk("Senolytic X mouse lifespan","therapy","animal",120.0,true,false,false,false,25.0),
        mk("Metformin-like longevity cohort","therapy","cohort",4200.0,true,true,true,false,12.0),
        mk("NAD booster supplement","supplement","anecdote",30.0,false,false,true,true,40.0),
        mk("Partial reprogramming in cells","therapy","in_vitro",0.0,true,false,false,false,60.0),
        mk("Exercise-mimetic pill RCT","therapy","rct",640.0,true,false,true,false,18.0),
    ]
}
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"score\":{:.1},\"grade\":\"{}\",\"detail\":\"{}\",\"flags\":[{}]}}",
        esc(&i.name), i.score, i.grade, esc(&i.detail),
        i.flags.iter().map(|f| format!("\"{}\"", f)).collect::<Vec<_>>().join(","))).collect();
    format!("{{\"items\":[{}],\"mean_score\":{:.1},\"strongest\":\"{}\",\"speculative\":{},\"count\":{},\"hero_value\":{:.1},\"hero_display\":\"{:.1}\",\"hero_detail\":\"mean evidence score / 100 (never 100: proof is provisional)\"}}",
        items.join(","), s.mean_score, esc(&s.strongest), s.speculative, s.count, s.mean_score, s.mean_score)
}
