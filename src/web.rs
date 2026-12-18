//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan_rice, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19110;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Rice and Grains Guide · ara1911</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#38bdf833,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#38bdf8}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#38bdf8;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center}.hero svg{max-width:100%;height:auto}.hero p{color:#38bdf8;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#38bdf8;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#38bdf8;border:1.5px solid #38bdf8;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#38bdf814;border:1px solid #38bdf855;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:26px;color:#38bdf8;word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px}.hero{display:flex;flex-wrap:wrap;align-items:center;gap:18px}.form{grid-template-columns:repeat(auto-fit,minmax(180px,1fr))!important}
</style></head><body>
<header><div><h1><span class="num">ara1911</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 200" width="320" height="200" role="img" aria-label="hero"><path d="M110 78 q-14 -18 0 -34 q14 -16 0 -32" fill="none" stroke="#38bdf8" stroke-width="6" stroke-linecap="round" opacity="0.8"/><path d="M160 78 q-14 -18 0 -34 q14 -16 0 -32" fill="none" stroke="#38bdf8" stroke-width="6" stroke-linecap="round" opacity="0.8"/><path d="M210 78 q-14 -18 0 -34 q14 -16 0 -32" fill="none" stroke="#38bdf8" stroke-width="6" stroke-linecap="round" opacity="0.8"/><rect x="70" y="86" width="180" height="14" rx="7" fill="#38bdf8"/><path d="M80 100 h160 l-14 74 a10 10 0 0 1 -10 8 h-112 a10 10 0 0 1 -10 -8 z" fill="#1b2637" stroke="#3a4a63" stroke-width="3"/><ellipse cx="105" cy="132" rx="9" ry="5" fill="#38bdf8" opacity="0.75" transform="rotate(-25 105 132)"/><ellipse cx="129" cy="150" rx="9" ry="5" fill="#38bdf8" opacity="0.75" transform="rotate(-25 129 150)"/><ellipse cx="153" cy="132" rx="9" ry="5" fill="#38bdf8" opacity="0.75" transform="rotate(-25 153 132)"/><ellipse cx="177" cy="150" rx="9" ry="5" fill="#38bdf8" opacity="0.75" transform="rotate(-25 177 150)"/><ellipse cx="201" cy="132" rx="9" ry="5" fill="#38bdf8" opacity="0.75" transform="rotate(-25 201 132)"/></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Rice and Grains Guide", "subtitle": "Water ratios and resting guide for rice and grains", "hero": "The pot, steaming quietly", "run": "Calculate water", "demo": "Load demo", "result": "Cooking plan", "note": "Cool leftover rice quickly and refrigerate; reheat thoroughly.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_grain": "Grain", "f_dry_cups": "Dry cups", "f_method": "Method", "opt_jasmine": "Jasmine rice", "opt_basmati": "Basmati", "opt_brown": "Brown rice", "opt_arborio": "Arborio", "opt_quinoa": "Quinoa", "opt_wild": "Wild rice", "opt_absorption": "Absorption", "opt_rice_cooker": "Rice cooker", "opt_pasta_method": "Pasta method", "r_water_ml": "Water (ml)", "r_ratio": "Water ratio", "r_cook_min": "Cook (min)", "r_rest_min": "Rest (min)", "r_cooked_cups": "Cooked cups", "r_servings": "Servings", "r_warnings": "Warnings", "w_soak_brown": "Brown rice benefits from a 30 min soak.", "w_rinse_quinoa": "Rinse quinoa to remove bitter saponin.", "w_stir_arborio": "Arborio wants stirring and gradual liquid (risotto style).", "w_drain": "Pasta method: use plenty of water and drain; volume shown is a minimum."}, "pt": {"title": "Rice and Grains Guide", "subtitle": "Guia de proporções de água e descanso para arroz e grãos", "hero": "A panela, soltando vapor em silêncio", "run": "Calcular água", "demo": "Carregar demo", "result": "Plano de cozimento", "note": "Resfrie sobras de arroz rápido e refrigere; reaqueça bem.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_grain": "Grão", "f_dry_cups": "Xícaras secas", "f_method": "Método", "opt_jasmine": "Arroz jasmim", "opt_basmati": "Basmati", "opt_brown": "Arroz integral", "opt_arborio": "Arbóreo", "opt_quinoa": "Quinoa", "opt_wild": "Arroz selvagem", "opt_absorption": "Absorção", "opt_rice_cooker": "Panela elétrica", "opt_pasta_method": "Método da massa", "r_water_ml": "Água (ml)", "r_ratio": "Proporção de água", "r_cook_min": "Cozinhar (min)", "r_rest_min": "Descanso (min)", "r_cooked_cups": "Xícaras cozidas", "r_servings": "Porções", "r_warnings": "Alertas", "w_soak_brown": "Arroz integral se beneficia de 30 min de molho.", "w_rinse_quinoa": "Lave a quinoa para tirar a saponina amarga.", "w_stir_arborio": "Arbóreo pede mexer e líquido aos poucos (estilo risoto).", "w_drain": "Método da massa: use bastante água e escorra; o volume é um mínimo."}, "es": {"title": "Rice and Grains Guide", "subtitle": "Guía de proporciones de agua y reposo para arroz y granos", "hero": "La olla, soltando vapor en silencio", "run": "Calcular agua", "demo": "Cargar demo", "result": "Plan de cocción", "note": "Enfría rápido el arroz sobrante y refrigera; recalienta bien.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_grain": "Grano", "f_dry_cups": "Tazas secas", "f_method": "Método", "opt_jasmine": "Arroz jazmín", "opt_basmati": "Basmati", "opt_brown": "Arroz integral", "opt_arborio": "Arborio", "opt_quinoa": "Quinoa", "opt_wild": "Arroz salvaje", "opt_absorption": "Absorción", "opt_rice_cooker": "Arrocera", "opt_pasta_method": "Método de la pasta", "r_water_ml": "Agua (ml)", "r_ratio": "Proporción de agua", "r_cook_min": "Cocer (min)", "r_rest_min": "Reposo (min)", "r_cooked_cups": "Tazas cocidas", "r_servings": "Porciones", "r_warnings": "Avisos", "w_soak_brown": "El arroz integral mejora con 30 min de remojo.", "w_rinse_quinoa": "Enjuaga la quinoa para quitar la saponina amarga.", "w_stir_arborio": "El arborio pide remover y líquido gradual (estilo risotto).", "w_drain": "Método de la pasta: usa mucha agua y escurre; el volumen es un mínimo."}};
var FIELDS=[{"id": "grain", "type": "select", "options": ["jasmine", "basmati", "brown", "arborio", "quinoa", "wild"], "default": "jasmine"}, {"id": "dry_cups", "type": "number", "options": null, "default": 2}, {"id": "method", "type": "select", "options": ["absorption", "rice_cooker", "pasta_method"], "default": "absorption"}];
var lang=localStorage.getItem("ara1911-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):x;}).join(" ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/rice",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1911-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body);
}

fn handle(mut stream: std::net::TcpStream, port: u16) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut body_start = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if body_start.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        body_start = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(start) = body_start {
                    if buf.len() >= start + content_length {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1911\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") => {
            let r = plan_rice(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/rice") => match parse_input(body).and_then(|i| plan_rice(&i)) {
            Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1911 http://127.0.0.1:{}", actual);
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}
