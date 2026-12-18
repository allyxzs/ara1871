//! HTTP server bound to 127.0.0.1 only (std TcpListener).
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json::values_from_json;
use crate::nucleo::{analysis_json, analyze, demo_json, FIELDS};

pub const PORT: u16 = 18710;

// Trilingual page (EN default, PT, ES) — warning triangle road.
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Road Safety Trip Checklist · ARA 1871</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(1100px 520px at 85% -10%,#fb923c33,transparent),radial-gradient(800px 420px at -10% 110%,#facc152e,transparent),#120d08;color:#f1f5f9;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
.eyebrow{color:#fb923c;font-weight:800;letter-spacing:.18em;font-size:12px}
h1{margin:4px 0;font-size:clamp(28px,4.6vw,46px);line-height:1.05}
.slogan{color:#cbd5e1;font-size:clamp(15px,2vw,19px);max-width:640px}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);padding:5px;border-radius:999px;backdrop-filter:blur(8px)}
.langs button{border:0;background:transparent;color:#cbd5e1;padding:8px 16px;border-radius:999px;font-weight:800;cursor:pointer}
.langs button.on{background:#fb923c;color:#111827}
.hero{margin:22px 0;background:rgba(255,255,255,.045);border:1px solid rgba(255,255,255,.12);border-radius:26px;padding:16px;backdrop-filter:blur(10px);box-shadow:0 24px 60px rgba(0,0,0,.35)}
.hero svg{width:100%;height:auto;display:block}.hot{cursor:pointer;transition:opacity .2s}.hot:hover{opacity:.75}.hot.sel{filter:drop-shadow(0 0 10px #fb923c)}
.pill{display:inline-block;margin-top:10px;padding:6px 14px;border-radius:999px;border:1px solid #fb923c88;color:#fb923c;font-weight:700;font-size:13px;min-height:30px}
.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px}
@media(max-width:820px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.12);border-radius:26px;padding:20px;backdrop-filter:blur(10px)}
.card h2{margin:0 0 14px;font-size:19px}
.stats{display:flex;flex-wrap:wrap;gap:10px;margin-bottom:14px}
.stat{flex:1 1 120px;background:rgba(0,0,0,.28);border-radius:16px;padding:12px}
.stat b{display:block;font-size:26px;color:#fb923c;overflow-wrap:anywhere}.stat span{color:#94a3b8;font-size:12px;text-transform:uppercase;letter-spacing:.08em}
.item{display:grid;grid-template-columns:minmax(110px,1fr) 2fr 64px;gap:10px;align-items:center;padding:8px 0;border-top:1px solid rgba(255,255,255,.07)}
.bar{height:12px;background:rgba(255,255,255,.09);border-radius:999px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#facc15,#fb923c);border-radius:999px}
.item b{text-align:right;font-size:18px}
.field{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;align-items:center;padding:10px 0;border-top:1px solid rgba(255,255,255,.07)}
.inwrap{display:flex;align-items:center;gap:8px}.inwrap em{color:#94a3b8;font-style:normal;min-width:34px}
input{width:118px;padding:10px 12px;border-radius:12px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#fff;font-size:16px}
button.cta{width:100%;margin-top:16px;padding:15px;border:0;border-radius:999px;background:linear-gradient(90deg,#fb923c,#facc15);color:#111827;font-size:16px;font-weight:900;cursor:pointer}
.big{font-size:64px;font-weight:900;color:#fb923c;line-height:1}
.band{display:inline-block;padding:5px 14px;border-radius:999px;background:#fb923c26;border:1px solid #fb923c88;font-weight:800}
ul{margin:8px 0;padding-left:20px;color:#e2e8f0}li{margin:6px 0}
.deriv{display:flex;flex-wrap:wrap;gap:10px}.deriv div{flex:1 1 160px;background:rgba(0,0,0,.28);border-radius:16px;padding:12px}
.deriv b{display:block;font-size:26px;color:#facc15}
footer{color:#94a3b8;margin-top:22px;font-size:14px;line-height:1.55}
</style></head><body><div class="wrap">
<header><div><div class="eyebrow">ARA 1871 · 127.0.0.1:18710</div><h1 data-i18n="title"></h1>
<div class="slogan" data-i18n="slogan"></div></div>
<nav class="langs" aria-label="language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><svg viewBox="0 0 680 230" role="img" aria-label="warning triangle"><g class="hot" data-label="Triangle"><path d="M340 22 L452 200 L228 200 Z" fill="none" stroke="#fb923c" stroke-width="20" stroke-linejoin="round"/><rect x="332" y="92" width="16" height="58" rx="8" fill="#facc15"/><circle cx="340" cy="172" r="10" fill="#facc15"/></g><path d="M20 208 H660" stroke="#f8fafc" stroke-opacity=".35" stroke-width="5" stroke-dasharray="34 22"/><g class="hot" data-label="Cone"><path d="M96 208 L122 140 L148 208 Z" fill="#fb923c"/><rect x="104" y="176" width="36" height="10" fill="#f8fafc"/></g><g class="hot" data-label="Cone"><path d="M532 208 L558 140 L584 208 Z" fill="#fb923c"/><rect x="540" y="176" width="36" height="10" fill="#f8fafc"/></g></svg><span class="pill" id="selPill">—</span></section>
<main class="grid">
<section class="card" id="demoCard"><h2 data-i18n="demo"></h2><div class="stats" id="stats"></div><div id="items"></div></section>
<section class="card"><h2 data-i18n="form"></h2><p data-i18n="desc" style="color:#cbd5e1"></p><label class="field"><span data-i18n="f_tireTreadMm"></span><span class="inwrap"><input type="number" id="in_tireTreadMm" value="5" min="0" max="12" step="any"><em>mm</em></span></label><label class="field"><span data-i18n="f_brakePadMm"></span><span class="inwrap"><input type="number" id="in_brakePadMm" value="8" min="0" max="20" step="any"><em>mm</em></span></label><label class="field"><span data-i18n="f_lightsWorking"></span><span class="inwrap"><input type="number" id="in_lightsWorking" value="8" min="0" max="12" step="any"><em>lights</em></span></label><label class="field"><span data-i18n="f_fluidLevelPct"></span><span class="inwrap"><input type="number" id="in_fluidLevelPct" value="85" min="0" max="100" step="any"><em>%</em></span></label><label class="field"><span data-i18n="f_driverRestHours"></span><span class="inwrap"><input type="number" id="in_driverRestHours" value="7" min="0" max="16" step="any"><em>h</em></span></label>
<button class="cta" id="calc" data-i18n="calc"></button>
<h2 style="margin-top:22px" data-i18n="result"></h2><div id="out"></div></section>
</main>
<footer><p data-i18n="privacy"></p><p><b data-i18n="limits"></b>: <span data-i18n="limitsText"></span></p></footer>
</div><script>
var I18N={"en": {"demo": "Demo comparison", "form": "Your plan", "calc": "Calculate score", "result": "Result", "score": "Score", "excellent": "Excellent", "good": "Good", "watch": "Watch", "risky": "Risky", "recs": "Recommendations", "derived": "Key numbers", "best": "Best", "worst": "Weakest", "average": "Average", "items": "items", "selected": "Selected", "privacy": "Local and private: runs only on 127.0.0.1, no account, no telemetry, no external network.", "limits": "Honest limits", "loading": "Loading demo…", "error": "Please check the values and try again.", "none": "No weak points — keep the margins.", "band": "Band", "points": "pts", "title": "Road Safety Trip Checklist", "slogan": "Tires, brakes, lights, fluids, rest — inspect before the triangle is needed.", "desc": "Inspect vehicle trip readiness from tire tread, brake pads, working lights, fluid level and driver rest; compare fictional vehicles and estimate stopping distance at 90 km/h plus kilometres until brake service.", "limitsText": "A checklist score never replaces a licensed mechanic's inspection or official vehicle-safety rules — if anything feels wrong, do not drive.", "f_tireTreadMm": "Tire tread depth", "r_tireTreadMm": "Replace tires before tread nears 1.6 mm", "f_brakePadMm": "Brake pad thickness", "r_brakePadMm": "Service brakes before pads thin to 3 mm", "f_lightsWorking": "Working lights", "r_lightsWorking": "Fix every lamp before a night leg", "f_fluidLevelPct": "Fluid levels", "r_fluidLevelPct": "Top up oil, coolant and washer fluid", "f_driverRestHours": "Driver rest last night", "r_driverRestHours": "Sleep 8 h before a long driving day", "d1": "Stopping distance at 90 km/h", "d2": "Km until brake service (rough)"}, "pt": {"demo": "Comparação da demo", "form": "Seu plano", "calc": "Calcular pontuação", "result": "Resultado", "score": "Pontuação", "excellent": "Excelente", "good": "Bom", "watch": "Atenção", "risky": "Arriscado", "recs": "Recomendações", "derived": "Números-chave", "best": "Melhor", "worst": "Mais fraco", "average": "Média", "items": "itens", "selected": "Selecionado", "privacy": "Local e privado: roda só em 127.0.0.1, sem conta, sem telemetria, sem rede externa.", "limits": "Limites honestos", "loading": "Carregando demo…", "error": "Confira os valores e tente de novo.", "none": "Sem pontos fracos — mantenha as margens.", "band": "Faixa", "points": "pts", "title": "Road Safety Trip Checklist", "slogan": "Pneus, freios, luzes, fluidos, descanso — inspecione antes de precisar do triângulo.", "desc": "Inspecione a prontidão do veículo a partir de sulco dos pneus, pastilhas de freio, luzes funcionando, nível de fluidos e descanso do motorista; compare veículos fictícios e estime distância de parada a 90 km/h e quilômetros até a revisão dos freios.", "limitsText": "A pontuação de uma lista nunca substitui a inspeção de um mecânico habilitado nem as regras oficiais de segurança veicular — se algo parecer errado, não dirija.", "f_tireTreadMm": "Sulco dos pneus", "r_tireTreadMm": "Troque os pneus antes de o sulco chegar a 1,6 mm", "f_brakePadMm": "Espessura das pastilhas", "r_brakePadMm": "Revise os freios antes de as pastilhas chegarem a 3 mm", "f_lightsWorking": "Luzes funcionando", "r_lightsWorking": "Conserte todas as lâmpadas antes de trecho noturno", "f_fluidLevelPct": "Nível de fluidos", "r_fluidLevelPct": "Complete óleo, arrefecimento e água do limpador", "f_driverRestHours": "Descanso do motorista", "r_driverRestHours": "Durma 8 h antes de um dia longo de estrada", "d1": "Distância de parada a 90 km/h", "d2": "Km até revisão dos freios (aprox.)"}, "es": {"demo": "Comparación de la demo", "form": "Su plan", "calc": "Calcular puntuación", "result": "Resultado", "score": "Puntuación", "excellent": "Excelente", "good": "Bueno", "watch": "Atención", "risky": "Arriesgado", "recs": "Recomendaciones", "derived": "Cifras clave", "best": "Mejor", "worst": "Más débil", "average": "Promedio", "items": "ítems", "selected": "Seleccionado", "privacy": "Local y privado: funciona solo en 127.0.0.1, sin cuenta, sin telemetría, sin red externa.", "limits": "Límites honestos", "loading": "Cargando demo…", "error": "Revise los valores e inténtelo de nuevo.", "none": "Sin puntos débiles — mantenga los márgenes.", "band": "Nivel", "points": "pts", "title": "Road Safety Trip Checklist", "slogan": "Neumáticos, frenos, luces, fluidos, descanso — inspeccione antes de necesitar el triángulo.", "desc": "Inspeccione la preparación del vehículo según dibujo de neumáticos, pastillas de freno, luces funcionando, nivel de fluidos y descanso del conductor; compare vehículos ficticios y estime distancia de frenado a 90 km/h y kilómetros hasta el servicio de frenos.", "limitsText": "La puntuación de una lista nunca sustituye la inspección de un mecánico habilitado ni las normas oficiales de seguridad vial — si algo parece mal, no conduzca.", "f_tireTreadMm": "Dibujo de neumáticos", "r_tireTreadMm": "Cambie neumáticos antes de llegar a 1,6 mm", "f_brakePadMm": "Grosor de pastillas", "r_brakePadMm": "Revise frenos antes de que las pastillas lleguen a 3 mm", "f_lightsWorking": "Luces funcionando", "r_lightsWorking": "Repare todas las luces antes de un tramo nocturno", "f_fluidLevelPct": "Nivel de fluidos", "r_fluidLevelPct": "Complete aceite, refrigerante y limpiaparabrisas", "f_driverRestHours": "Descanso del conductor", "r_driverRestHours": "Duerma 8 h antes de un día largo de carretera", "d1": "Distancia de frenado a 90 km/h", "d2": "Km hasta servicio de frenos (aprox.)"}};var KEYS=["tireTreadMm", "brakePadMm", "lightsWorking", "fluidLevelPct", "driverRestHours"];var UNITS=["m", "km"];var lang="en";
try{var saved=localStorage.getItem("ara1871-lang");if(saved&&I18N[saved])lang=saved;}catch(e){}
function t(k){return I18N[lang][k]||k;}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t(el.getAttribute("data-i18n"));});
 document.querySelectorAll(".langs button").forEach(function(b){b.classList.toggle("on",b.getAttribute("data-lang")===lang);});
 loadDemo();}
document.querySelectorAll(".langs button").forEach(function(b){b.addEventListener("click",function(){lang=b.getAttribute("data-lang");
 try{localStorage.setItem("ara1871-lang",lang);}catch(e){} apply();});});
document.querySelectorAll(".hot").forEach(function(el){el.addEventListener("click",function(){
 document.querySelectorAll(".hot").forEach(function(x){x.classList.remove("sel");});el.classList.add("sel");
 document.getElementById("selPill").textContent=t("selected")+": "+el.getAttribute("data-label");});});
function esc(s){return String(s).replace(/[&<>"]/g,function(c){return {"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c];});}
function loadDemo(){fetch("/api/demo").then(function(r){return r.json();}).then(function(d){
 var s=d.summary;
 document.getElementById("stats").innerHTML=
  '<div class="stat"><b>'+s.average+'</b><span>'+t("average")+' / 100</span></div>'+
  '<div class="stat"><b>'+esc(s.best)+'</b><span>'+t("best")+'</span></div>'+
  '<div class="stat"><b>'+esc(s.worst)+'</b><span>'+t("worst")+'</span></div>';
 document.getElementById("items").innerHTML=d.items.map(function(it){
  return '<div class="item"><span>'+esc(it.name)+'</span><div class="bar"><i style="width:'+it.score+'%"></i></div><b>'+it.score+'</b></div>';}).join("");
}).catch(function(){document.getElementById("items").textContent=t("error");});}
document.getElementById("calc").addEventListener("click",function(){
 var body={};KEYS.forEach(function(k){body[k]=parseFloat(document.getElementById("in_"+k).value);});
 fetch("/api/inspect",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)})
 .then(function(r){return r.json();}).then(function(d){
  if(d.error){document.getElementById("out").textContent=t("error")+" ("+d.error+")";return;}
  var recs=d.recommendations.length?d.recommendations.map(function(k){return "<li>"+esc(t("r_"+k))+"</li>";}).join(""):"<li>"+t("none")+"</li>";
  document.getElementById("out").innerHTML='<div class="big">'+d.score+'</div><span class="band">'+t(d.band)+'</span>'+
   '<h3>'+t("derived")+'</h3><div class="deriv"><div><b>'+d.derived[0]+" "+UNITS[0]+'</b><span>'+t("d1")+'</span></div>'+
   '<div><b>'+d.derived[1]+" "+UNITS[1]+'</b><span>'+t("d2")+'</span></div></div>'+
   '<h3>'+t("recs")+'</h3><ul>'+recs+'</ul>';
 }).catch(function(){document.getElementById("out").textContent=t("error");});});
apply();
</script></body></html>"##;

pub fn route(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara1871\",\"porta\":{}}}", PORT)),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/inspect") => {
            let keys: Vec<&str> = FIELDS.iter().map(|f| f.key).collect();
            match values_from_json(body, &keys).and_then(|v| analyze(&v)) {
                Ok(r) => (200, "application/json", analysis_json(&r)),
                Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
            }
        }
        _ => (404, "application/json", "{\"error\":\"not_found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1871 Road Safety Trip Checklist at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or("GET").to_string();
        let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        let (status, ctype, payload) = route(&method, &path, &body);
        let reason = if status == 200 { "OK" } else if status == 400 { "Bad Request" } else { "Not Found" };
        let _ = write!(stream, "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status, reason, ctype, payload.len(), payload);
    }
    Ok(())
}
