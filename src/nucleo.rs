//! Core scoring for ARA 1871 Road Safety Trip Checklist (std only, no external crates).

pub struct Field {
    pub key: &'static str,
    pub unit: &'static str,
    pub min: f64,
    pub max: f64,
    pub weight: f64,
    pub mode: &'static str,
    pub lo: f64,
    pub hi: f64,
}

pub const FIELDS: &[Field] = &[
    Field { key: "tireTreadMm", unit: "mm", min: 0.0, max: 12.0, weight: 25.0, mode: "high", lo: 1.6, hi: 6.0 },
    Field { key: "brakePadMm", unit: "mm", min: 0.0, max: 20.0, weight: 25.0, mode: "high", lo: 3.0, hi: 12.0 },
    Field { key: "lightsWorking", unit: "lights", min: 0.0, max: 12.0, weight: 20.0, mode: "high", lo: 4.0, hi: 8.0 },
    Field { key: "fluidLevelPct", unit: "%", min: 0.0, max: 100.0, weight: 15.0, mode: "high", lo: 40.0, hi: 100.0 },
    Field { key: "driverRestHours", unit: "h", min: 0.0, max: 16.0, weight: 15.0, mode: "high", lo: 4.0, hi: 8.0 },
];

pub const DEMO: &[(&str, [f64; 5])] = &[
    ("Family Hatch", [6.5, 10.0, 8.0, 95.0, 8.0]),
    ("Old Pickup", [2.2, 4.0, 6.0, 55.0, 5.0]),
    ("City Compact", [5.0, 8.0, 8.0, 85.0, 7.0]),
    ("Delivery Van", [3.4, 5.5, 7.0, 70.0, 6.0]),
    ("Weekend SUV", [7.0, 11.0, 8.0, 100.0, 8.0]),
    ("Tired Sedan", [1.8, 3.2, 5.0, 40.0, 4.0]),
];

#[derive(Debug, Clone)]
pub struct Analysis {
    pub score: f64,
    pub band: &'static str,
    pub components: Vec<(&'static str, f64, f64)>,
    pub recommendations: Vec<&'static str>,
    pub derived: [f64; 2],
    pub values: Vec<f64>,
}

pub fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

pub fn band_of(score: f64) -> &'static str {
    if score >= 85.0 { "excellent" } else if score >= 70.0 { "good" }
    else if score >= 50.0 { "watch" } else { "risky" }
}

fn component(f: &Field, v: f64) -> f64 {
    let t = match f.mode {
        "high" => (v - f.lo) / (f.hi - f.lo),
        "low" => (f.hi - v) / (f.hi - f.lo),
        _ if v >= f.lo && v <= f.hi => 1.0,
        _ if v < f.lo => 1.0 - (f.lo - v) / (f.lo.abs() * 0.8 + 10.0),
        _ => 1.0 - (v - f.hi) / (f.hi.abs() * 0.8 + 10.0),
    };
    round2(t.clamp(0.0, 1.0) * f.weight)
}

pub fn analyze(values: &[f64]) -> Result<Analysis, String> {
    if values.len() != FIELDS.len() {
        return Err("missing_or_invalid".to_string());
    }
    for (f, v) in FIELDS.iter().zip(values.iter()) {
        if !v.is_finite() {
            return Err(format!("missing_or_invalid:{}", f.key));
        }
        if *v < f.min || *v > f.max {
            return Err(format!("out_of_range:{}", f.key));
        }
    }
    let components: Vec<_> = FIELDS.iter().zip(values.iter())
        .map(|(f, v)| (f.key, component(f, *v), f.weight)).collect();
    let score = round2(components.iter().map(|c| c.1).sum());
    let recommendations = components.iter().filter(|c| c.1 < c.2 * 0.6).map(|c| c.0).collect();
    let tireTreadMm = values[0]; let _ = tireTreadMm;
    let brakePadMm = values[1]; let _ = brakePadMm;
    let lightsWorking = values[2]; let _ = lightsWorking;
    let fluidLevelPct = values[3]; let _ = fluidLevelPct;
    let driverRestHours = values[4]; let _ = driverRestHours;
    let derived = [round2(25.0 + 625.0 / (2.0 * (4.5 + tireTreadMm * 0.35 + brakePadMm * 0.12))), round2(brakePadMm * 4000.0)];
    Ok(Analysis { score, band: band_of(score), components, recommendations, derived, values: values.to_vec() })
}

#[derive(Debug, Clone)]
pub struct DemoEntry {
    pub name: &'static str,
    pub score: f64,
    pub band: &'static str,
    pub recommendations: Vec<&'static str>,
    pub derived: [f64; 2],
}

pub fn demo_items() -> Vec<DemoEntry> {
    DEMO.iter().map(|(name, vals)| {
        let r = analyze(vals).expect("demo values valid");
        DemoEntry { name, score: r.score, band: r.band, recommendations: r.recommendations, derived: r.derived }
    }).collect()
}

pub fn num(x: f64) -> String {
    let s = format!("{:.2}", x);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn demo_text() -> String {
    let items = demo_items();
    let avg = round2(items.iter().map(|i| i.score).sum::<f64>() / items.len() as f64);
    let best = items.iter().max_by(|x, y| x.score.partial_cmp(&y.score).unwrap()).unwrap();
    let worst = items.iter().min_by(|x, y| x.score.partial_cmp(&y.score).unwrap()).unwrap();
    let count = |b: &str| items.iter().filter(|i| i.band == b).count();
    let mut lines = vec![
        "ARA 1871 Road Safety Trip Checklist — demo (fictional data, 2026-12-18)".to_string(),
        format!("Items: {} · Average: {}/100 · Best: {} ({}) · Worst: {} ({})",
            items.len(), num(avg), best.name, num(best.score), worst.name, num(worst.score)),
        format!("Bands: excellent {} · good {} · watch {} · risky {}",
            count("excellent"), count("good"), count("watch"), count("risky")),
    ];
    for it in &items {
        lines.push(format!("  {} — {} {}", it.name, num(it.score), it.band));
    }
    let recs = if worst.recommendations.is_empty() { "none".to_string() } else { worst.recommendations.join(", ") };
    lines.push(format!("Recommendations for worst: {}", recs));
    lines.join("\n")
}

pub fn analysis_json(r: &Analysis) -> String {
    let comps: Vec<String> = r.components.iter()
        .map(|(k, p, m)| format!("{{\"key\":\"{}\",\"points\":{},\"max\":{}}}", k, num(*p), num(*m))).collect();
    let recs: Vec<String> = r.recommendations.iter().map(|k| format!("\"{}\"", k)).collect();
    let input: Vec<String> = FIELDS.iter().zip(r.values.iter())
        .map(|(f, v)| format!("\"{}\":{}", f.key, num(*v))).collect();
    format!("{{\"score\":{},\"band\":\"{}\",\"components\":[{}],\"recommendations\":[{}],\"derived\":[{},{}],\"input\":{{{}}}}}",
        num(r.score), r.band, comps.join(","), recs.join(","), num(r.derived[0]), num(r.derived[1]), input.join(","))
}

pub fn demo_json() -> String {
    let items = demo_items();
    let avg = round2(items.iter().map(|i| i.score).sum::<f64>() / items.len() as f64);
    let best = items.iter().max_by(|x, y| x.score.partial_cmp(&y.score).unwrap()).unwrap();
    let worst = items.iter().min_by(|x, y| x.score.partial_cmp(&y.score).unwrap()).unwrap();
    let count = |b: &str| items.iter().filter(|i| i.band == b).count();
    let entries: Vec<String> = items.iter().map(|it| {
        let recs: Vec<String> = it.recommendations.iter().map(|k| format!("\"{}\"", k)).collect();
        format!("{{\"name\":\"{}\",\"score\":{},\"band\":\"{}\",\"recommendations\":[{}],\"derived\":[{},{}]}}",
            it.name, num(it.score), it.band, recs.join(","), num(it.derived[0]), num(it.derived[1]))
    }).collect();
    format!("{{\"items\":[{}],\"summary\":{{\"count\":{},\"average\":{},\"best\":\"{}\",\"bestScore\":{},\"worst\":\"{}\",\"worstScore\":{},\"bands\":{{\"excellent\":{},\"good\":{},\"watch\":{},\"risky\":{}}}}}}}",
        entries.join(","), items.len(), num(avg), best.name, num(best.score), worst.name, num(worst.score),
        count("excellent"), count("good"), count("watch"), count("risky"))
}
