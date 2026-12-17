//! Local HTTP server (std only) + trilingual page.
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::{json, nucleo};
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1275 — Internal Training Manager</title>
<style>
:root{--a:#4ade80;--a2:#16a34a}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,var(--a2),transparent 60%),radial-gradient(800px 500px at 110% 110%,var(--a),transparent 55%),#07130c;color:#ecfdf5}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.18);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ecfdf5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,var(--a),var(--a2));color:#111}
.badge{padding:8px 12px;font-weight:800;color:var(--a)}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 6px;line-height:1.05}.sub{color:#a7c4b5;max-width:760px;line-height:1.55;font-size:18px}
.card{background:rgba(20,60,35,.55);border:1px solid rgba(255,255,255,.16);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.metrics{display:grid;gap:14px}.metric{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:22px;padding:18px}
.metric span{color:#a7c4b5;display:block;overflow-wrap:anywhere}.metric b{font-size:44px;display:block;margin-top:6px;color:var(--a)}
.item{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.13)}
.item .top{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;align-items:center}
.tag{border-radius:999px;padding:4px 12px;font-size:13px;font-weight:800;background:rgba(255,255,255,.12)}
.tag.ok{color:#4ade80}.tag.warn{color:#facc15}.tag.alert{color:#f87171}
.detail{color:#a7c4b5;line-height:1.5;overflow-wrap:anywhere}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:10px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,var(--a),var(--a2))}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,var(--a),var(--a2));color:#111;cursor:pointer;margin:12px 8px 0 0}
.note{color:#a7c4b5;font-size:14px;line-height:1.55;margin-top:16px}
.items{display:grid;gap:12px}.item{border-left:6px solid var(--a);border-radius:14px;padding:14px 18px}.metrics{grid-template-columns:repeat(auto-fit,minmax(170px,1fr))}.metric{border-top:4px solid var(--a)}
@media(max-width:560px){.wrap{padding:14px}.metric b{font-size:34px}.item{border-radius:18px}}
</style></head><body><div class="wrap">
<header><div class="pill"><span class="badge">ARA 1275</span><span class="badge" data-i18n="badge"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="results"></h2><div class="metrics" id="metrics"></div></section>
<section class="card"><h2 data-i18n="list"></h2><div class="items" id="items"></div></section>
<section class="card"><p class="note" data-i18n="input"></p>
<textarea id="input"></textarea><br>
<button class="btn" id="demo" data-i18n="run"></button><button class="btn" id="run" data-i18n="analyze"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="footer"></p></div>
<script id="i18n-data" type="application/json">{"en": {"title": "Internal Training Manager", "subtitle": "Training tracks per team, completion and deadlines — organized on your machine only.", "list": "Training tracks by team", "m1": "Tracks", "m2": "Overall completion %", "m3": "Planned hours", "m4": "Tracks at risk", "badge": "Local · Private · Offline", "run": "Run demo", "analyze": "Analyze my JSON", "input": "Paste JSON like the example and analyze locally — nothing leaves this machine.", "results": "Results", "score": "score", "ok": "on track", "warn": "attention", "alert": "urgent", "updated": "Updated.", "error": "Invalid JSON or fields.", "footer": "Honest limits: a local organizer based only on the data you provide. It does not replace your LMS, HR records or professional judgment; check people data against your official systems before acting."}, "pt": {"title": "Gestor de Treinamento Interno", "subtitle": "Trilhas de capacitação por equipe, conclusões e prazos — organizados só na sua máquina.", "list": "Trilhas de capacitação por equipe", "m1": "Trilhas", "m2": "Conclusão geral %", "m3": "Horas planejadas", "m4": "Trilhas em risco", "badge": "Local · Privado · Offline", "run": "Executar demo", "analyze": "Analisar meu JSON", "input": "Cole JSON como o exemplo e analise localmente — nada sai desta máquina.", "results": "Resultados", "score": "pontuação", "ok": "no caminho", "warn": "atenção", "alert": "urgente", "updated": "Atualizado.", "error": "JSON ou campos inválidos.", "footer": "Limites honestos: organizador local baseado apenas nos dados que você fornece. Não substitui seu LMS, registros de RH ou julgamento profissional; confira dados de pessoas nos sistemas oficiais antes de agir."}, "es": {"title": "Gestor de Capacitación Interna", "subtitle": "Rutas de capacitación por equipo, finalizaciones y plazos — organizados solo en tu máquina.", "list": "Rutas de capacitación por equipo", "m1": "Rutas", "m2": "Finalización general %", "m3": "Horas planificadas", "m4": "Rutas en riesgo", "badge": "Local · Privado · Sin conexión", "run": "Ejecutar demo", "analyze": "Analizar mi JSON", "input": "Pega JSON como el ejemplo y analiza localmente — nada sale de esta máquina.", "results": "Resultados", "score": "puntuación", "ok": "en camino", "warn": "atención", "alert": "urgente", "updated": "Actualizado.", "error": "JSON o campos no válidos.", "footer": "Límites honestos: organizador local basado solo en los datos que aportas. No sustituye tu LMS, registros de RR. HH. ni el juicio profesional; verifica los datos de personas en los sistemas oficiales antes de actuar."}}</script>
<script>
var I18N=JSON.parse(document.getElementById("i18n-data").textContent);
var lang=localStorage.getItem("ara1275-lang") || "en"; if(!I18N[lang])lang="en";
var data=null;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n];});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 if(data)render();}
function render(){var t=I18N[lang],s=data.summary;
 document.getElementById("metrics").innerHTML=["m1","m2","m3","m4"].map(function(k){
  return '<div class="metric"><span>'+esc(t[k])+'</span><b>'+esc(s[k])+'</b></div>';}).join("");
 document.getElementById("items").innerHTML=data.items.map(function(it){
  var w=Math.max(0,Math.min(100,it.score));
  return '<div class="item"><div class="top"><strong>'+esc(it.name)+'</strong><span class="tag '+it.status+'">'+esc(t[it.status])+' · '+esc(t.score)+' '+it.score+'</span></div><p class="detail">'+esc(it.detail)+'</p><div class="bar"><i style="width:'+w+'%"></i></div></div>';}).join("");}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1275-lang",lang);apply();};});
function loadDemo(){fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});}
document.getElementById("demo").onclick=function(){loadDemo();document.getElementById("msg").textContent=I18N[lang].updated;};
document.getElementById("run").onclick=function(){fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value})
 .then(function(r){if(!r.ok)throw 0;return r.json();}).then(function(d){data=d;render();document.getElementById("msg").textContent=I18N[lang].updated;})
 .catch(function(){document.getElementById("msg").textContent=I18N[lang].error;});};
document.getElementById("input").value=JSON.stringify({"tracks": [{"team": "Support", "course": "Customer Care Basics", "enrolled": 24, "completed": 21, "hours": 6, "due_days": 12}, {"team": "Sales", "course": "Product Playbook", "enrolled": 18, "completed": 9, "hours": 8, "due_days": 4}, {"team": "Operations", "course": "Workplace Safety", "enrolled": 32, "completed": 30, "hours": 4, "due_days": 20}, {"team": "Engineering", "course": "Secure Coding", "enrolled": 15, "completed": 6, "hours": 10, "due_days": 3}, {"team": "People", "course": "Inclusive Hiring", "enrolled": 10, "completed": 10, "hours": 3, "due_days": 30}]},null,2);
apply();loadDemo();
</script></body></html>
"#;
pub fn health() -> String { "{\"ok\":true,\"agente\":\"ara1275\",\"porta\":12750}".to_string() }
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health()),
        ("GET", "/api/demo") => {
            let r = nucleo::analyze(&nucleo::demo_tracks()).unwrap();
            (200, "application/json", json::result_json(&r))
        }
        ("POST", "/api/plan") => match json::parse_tracks(body).and_then(|t| nucleo::analyze(&t)) {
            Ok(r) => (200, "application/json", json::result_json(&r)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", json::escape(&e))),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:12750")?;
    println!("ARA 1275 at http://127.0.0.1:12750");
    for stream in listener.incoming() {
        let mut s = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let got = s.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..got]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (code, ctype, payload) = handle(method, path, body);
        let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, payload.len(), payload);
        let _ = s.write_all(resp.as_bytes());
    }
    Ok(())
}
