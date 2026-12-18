use ara1871::grafico::grafico_svg;
use ara1871::nucleo::{analyze, demo_items, demo_text, FIELDS};
use ara1871::web::{route, PAGE};

#[test]
fn ideal_scores_high() {
    let r = analyze(&[6.0, 12.0, 8.0, 100.0, 8.0]).unwrap();
    assert!(r.score >= 95.0, "{}", r.score);
    assert_eq!(r.band, "excellent");
    assert!(r.derived.iter().all(|v| v.is_finite()));
}

#[test]
fn poor_scores_low_with_recommendations() {
    let r = analyze(&[0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
    assert!(r.score < 50.0);
    assert!(r.recommendations.len() >= 3);
}

#[test]
fn validation_rejects_range_and_missing() {
    let mut over = [6.0, 12.0, 8.0, 100.0, 8.0];
    over[0] = FIELDS[0].max + 1.0;
    assert!(analyze(&over).is_err());
    assert!(analyze(&[]).is_err());
}

#[test]
fn demo_and_grafico_deterministic() {
    assert_eq!(demo_items().len(), 6);
    assert_eq!(demo_text(), demo_text());
    assert!(demo_text().contains("ARA 1871"));
    let svg = grafico_svg();
    assert!(svg.contains("#fb923c"));
    assert_eq!(svg, grafico_svg());
}

#[test]
fn routes_health_demo_post() {
    let (status, _, body) = route("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"agente\":\"ara1871\"") && body.contains("18710"));
    assert_eq!(route("GET", "/api/demo", "").0, 200);
    let entrada = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/entrada.json")).unwrap();
    let (status, _, body) = route("POST", "/api/inspect", &entrada);
    assert_eq!(status, 200);
    assert!(body.contains("\"score\""));
    assert_eq!(route("POST", "/api/inspect", "{}").0, 400);
    assert_eq!(route("GET", "/nope", "").0, 404);
}

#[test]
fn i18n_page_and_readmes() {
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "var lang=\"en\""] {
        assert!(PAGE.contains(s), "{}", s);
    }
    for key in ["title", "slogan", "calc", "limitsText", "d1", "d2"] {
        assert!(PAGE.matches(&format!("\"{}\":", key)).count() >= 3, "{}", key);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        assert!(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/")).join(f).exists(), "{}", f);
    }
    let md = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap();
    assert!(md.contains("README.pt-BR.md") && md.contains("README.es.md"));
}
