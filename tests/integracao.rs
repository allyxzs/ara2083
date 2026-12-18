
use ara2083::grafico::chart_svg;
use ara2083::json::parse_claims;
use ara2083::nucleo::{assess, demo_claims, grade_of, score_claim, summary_json, Claim};
use ara2083::web::PAGE;
fn claim(design: &str) -> Claim { Claim { name: "x".into(), kind: "therapy".into(), design: design.into(),
    sample: 500.0, peer_reviewed: true, replicated: true, human: true, conflict: false, claimed_effect_pct: 10.0 } }
#[test] fn rct_beats_anecdote() { assert!(score_claim(&claim("rct")).unwrap().score > score_claim(&claim("anecdote")).unwrap().score); }
#[test] fn score_never_100() { assert!(score_claim(&claim("rct")).unwrap().score <= 97.0); }
#[test] fn cryonics_capped() { let mut c = claim("none"); c.kind = "cryonics".into(); c.peer_reviewed = true;
    assert!(score_claim(&c).unwrap().score <= 15.0); }
#[test] fn conflict_penalized() { let mut c = claim("cohort"); let a = score_claim(&c).unwrap().score;
    c.conflict = true; assert!(score_claim(&c).unwrap().score < a); }
#[test] fn grades() { assert_eq!(grade_of(90.0), "strong"); assert_eq!(grade_of(10.0), "speculative"); }
#[test] fn unknown_design_errs() { assert!(score_claim(&claim("magic")).is_err()); }
#[test] fn demo_summary() { let s = assess(&demo_claims()).unwrap();
    assert_eq!(s.count, 6); assert_eq!(s.speculative, 3);
    assert!((s.mean_score - 41.7).abs() < 0.1); assert!(s.strongest.contains("cohort")); }
#[test] fn parse_example_shape() { let v = parse_claims(r#"{"claims":[{"name":"A","kind":"cryonics","design":"none","sample":0,"peer_reviewed":false,"replicated":false,"human":false,"conflict":true,"claimed_effect_pct":100}]}"#).unwrap();
    assert_eq!(v.len(), 1); assert!(v[0].conflict); }
#[test] fn json_shape() { let j = summary_json(&assess(&demo_claims()).unwrap());
    assert!(j.contains("\"mean_score\":41.7")); assert!(j.contains("revival_unproven")); }
#[test] fn chart_deterministic() { assert_eq!(chart_svg(), chart_svg()); assert!(chart_svg().contains("#e879f9")); }
#[test] fn page_trilingual() { for k in ["\"en\"","\"pt\"","\"es\"","localStorage","data-lang","revival_unproven"] {
    assert!(PAGE.contains(k), "missing {}", k); } }
#[test] fn readmes_exist_and_link() { for f in ["README.md","README.pt-BR.md","README.es.md"] {
    let t = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
    assert!(t.contains("README.pt-BR.md") && t.contains("README.es.md"), "{}", f); } }
