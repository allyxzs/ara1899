//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1899 — Central Transport Hub</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#713f12,transparent),radial-gradient(820px 520px at 112% 112%,#082f49,transparent),#0a0f1e;color:#f8fafc}
.wrap{max-width:1200px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#fbbf24,#38bdf8);color:#111827}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#cbd5e1;max-width:760px;line-height:1.55}
.panel{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 24px 60px rgba(0,0,0,.35)}
.stats{display:flex;flex-wrap:wrap;gap:14px;margin-top:18px}.stat{flex:1 1 160px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:16px 20px;backdrop-filter:blur(12px)}
.stat small{color:#fbbf24;font-weight:800;text-transform:uppercase;letter-spacing:.08em;font-size:12px}.stat b{display:block;font-size:clamp(26px,4vw,40px);margin-top:4px}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:14px;margin-top:14px}
.carditem{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);cursor:pointer;transition:transform .15s,border-color .15s;color:#f8fafc;text-decoration:none;display:block}
.carditem:hover{transform:translateY(-3px);border-color:#fbbf24}.carditem.sel{border-color:#fbbf24;box-shadow:0 0 0 2px #fbbf24 inset}
.carditem h3{margin:8px 0 4px;font-size:19px}.carditem p{margin:4px 0;color:#cbd5e1;line-height:1.5;font-size:14px}
.badge{display:inline-block;border-radius:999px;padding:4px 12px;font-size:12px;font-weight:800;background:linear-gradient(90deg,#fbbf24,#38bdf8);color:#111827}
.big{font-size:30px;font-weight:800;color:#fbbf24}
input[type=search]{width:100%;padding:14px 18px;border-radius:999px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#f8fafc;font-size:16px;margin-top:12px}
textarea{width:100%;min-height:130px;border-radius:18px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.4);color:#f8fafc;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#fbbf24,#38bdf8);color:#111827;cursor:pointer;margin-top:12px}
.note{color:#a8b6c8;font-size:14px;line-height:1.6;margin-top:16px}.detail{border-left:5px solid #fbbf24;padding:6px 0 6px 18px;margin-top:14px;line-height:1.6;color:#e2e8f0}
.grid{display:grid;grid-template-columns:1fr;gap:18px}.hero{text-align:center}.cards{display:grid;grid-template-columns:repeat(auto-fill,minmax(260px,1fr));gap:14px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1899</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="stats" id="stats"></div>
<div class="grid">
<section class="panel hero"><h2 data-i18n="hero"></h2><svg viewBox="0 0 560 320" width="100%" style="max-width:560px" role="img" aria-label="interchange hub rings"><circle cx="280" cy="160" r="140" fill="none" stroke="#fbbf24" stroke-width="4" opacity=".8"/><circle cx="280" cy="160" r="102" fill="none" stroke="#38bdf8" stroke-width="4" opacity=".7"/><circle cx="280" cy="160" r="64" fill="none" stroke="#fbbf24" stroke-width="4" opacity=".9"/><circle cx="280" cy="160" r="34" fill="#fbbf24"/><text x="280" y="168" text-anchor="middle" font-size="19" font-weight="800" fill="#111827">18xx</text><circle cx="280" cy="20" r="13" fill="#38bdf8"/><circle cx="420" cy="160" r="13" fill="#fbbf24"/><circle cx="280" cy="300" r="13" fill="#38bdf8"/><circle cx="140" cy="160" r="13" fill="#fbbf24"/><circle cx="352" cy="88" r="10" fill="#a78bfa"/><circle cx="208" cy="232" r="10" fill="#4ade80"/><circle cx="344" cy="160" r="10" fill="#fb923c"/><circle cx="216" cy="160" r="10" fill="#f43f5e"/><text x="280" y="316" text-anchor="middle" fill="#fcd34d" font-size="15" font-weight="700">1800 - 1898 · 99 AGENTS</text></svg><div class="detail" id="detail"></div></section>
<section class="panel"><h2 data-i18n="items"></h2>
<input type="search" id="search"><div class="pill" id="pills" style="margin-top:12px"></div>
<p class="note" id="showing"></p><div class="cards" id="cards"></div></section>
</div>
<section class="panel"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"all": "All", "search_ph": "Search…", "showing": "Showing", "detail": "Selected", "detail_hint": "Tap a card to pin its details here.", "try": "Try with your data", "run": "Run locally", "ok": "Updated locally.", "err": "Invalid JSON or values.", "title": "Central Transport Hub", "subtitle": "The interchange station of family 18xx: search and filter the 99 transport and travel agents (1800–1898) by text or language, then jump to each repository.", "hero": "Interchange rings", "items": "Catalog 1800–1898", "tryhint": "POST search like the example ({\"query\":\"coffee\",\"lang\":\"\"}) — or just use the search box above.", "limits": "Honest limits: this hub catalogs names, functions and languages from the family plan and links to each repository; it does not run, update or vouch for the 99 agents. Each agent is local-first and documents its own limits.", "stat_agents": "Agents shown", "stat_go": "Go", "stat_ts": "TypeScript", "stat_py": "Python", "stat_rs": "Rust"}, "pt": {"all": "Todos", "search_ph": "Buscar…", "showing": "Mostrando", "detail": "Selecionado", "detail_hint": "Toque num cartão para fixar os detalhes aqui.", "try": "Teste com seus dados", "run": "Executar localmente", "ok": "Atualizado localmente.", "err": "JSON ou valores inválidos.", "title": "Central de Transporte", "subtitle": "A estação de baldeação da família 18xx: busque e filtre os 99 agentes de transporte e viagens (1800–1898) por texto ou linguagem e salte para cada repositório.", "hero": "Anéis de baldeação", "items": "Catálogo 1800–1898", "tryhint": "Busca POST como o exemplo ({\"query\":\"coffee\",\"lang\":\"\"}) — ou use a caixa de busca acima.", "limits": "Limites honestos: esta central cataloga nomes, funções e linguagens do plano da família e linka cada repositório; ela não executa, atualiza nem garante os 99 agentes. Cada agente é local-first e documenta os próprios limites.", "stat_agents": "Agentes exibidos", "stat_go": "Go", "stat_ts": "TypeScript", "stat_py": "Python", "stat_rs": "Rust"}, "es": {"all": "Todos", "search_ph": "Buscar…", "showing": "Mostrando", "detail": "Seleccionado", "detail_hint": "Toca una tarjeta para fijar aquí sus detalles.", "try": "Prueba con tus datos", "run": "Ejecutar localmente", "ok": "Actualizado localmente.", "err": "JSON o valores no válidos.", "title": "Central de Transporte", "subtitle": "La estación de transbordo de la familia 18xx: busca y filtra los 99 agentes de transporte y viajes (1800–1898) por texto o lenguaje y salta a cada repositorio.", "hero": "Anillos de transbordo", "items": "Catálogo 1800–1898", "tryhint": "Búsqueda POST como el ejemplo ({\"query\":\"coffee\",\"lang\":\"\"}) — o usa el buscador de arriba.", "limits": "Límites honestos: esta central cataloga nombres, funciones y lenguajes del plan de la familia y enlaza cada repositorio; no ejecuta, actualiza ni garantiza los 99 agentes. Cada agente es local-first y documenta sus propios límites.", "stat_agents": "Agentes mostrados", "stat_go": "Go", "stat_ts": "TypeScript", "stat_py": "Python", "stat_rs": "Rust"}};
let lang=localStorage.getItem("ara1899-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=-1,filterBadge="",query="";
function t(k){return I18N[lang][k]||k;}
function badgeLabel(b){return I18N[lang]["badge_"+b]||b;}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function visible(){if(!data)return[];return data.cards.map(function(c,i){return[c,i];}).filter(function(p){
  const c=p[0]; if(filterBadge&&c.badge!==filterBadge)return false;
  if(query&&(c.title+" "+c.sub+" "+c.detail+" "+c.badge).toLowerCase().indexOf(query)<0)return false; return true;});}
function render(){if(!data)return;
 document.getElementById("stats").innerHTML=data.stats.map(function(s){
   return '<div class="stat"><small>'+esc(t(s.k))+'</small><b>'+esc(s.v)+'</b></div>';}).join("");
 const badges=[]; data.cards.forEach(function(c){if(badges.indexOf(c.badge)<0)badges.push(c.badge);});
 document.getElementById("pills").innerHTML='<button data-b="" class="'+(filterBadge===""?"on":"")+'">'+esc(t("all"))+'</button>'+
   badges.map(function(b){return '<button data-b="'+esc(b)+'" class="'+(filterBadge===b?"on":"")+'">'+esc(badgeLabel(b))+'</button>';}).join("");
 document.querySelectorAll("#pills button").forEach(function(b){b.onclick=function(){filterBadge=b.dataset.b;render();};});
 const vis=visible();
 document.getElementById("showing").textContent=t("showing")+" "+vis.length+" / "+data.cards.length;
 document.getElementById("cards").innerHTML=vis.map(function(p){const c=p[0],i=p[1];
   const inner='<span class="badge">'+esc(badgeLabel(c.badge))+'</span><h3>'+esc(c.title)+'</h3><p>'+esc(c.sub)+'</p><div class="big">'+esc(c.value)+'</div><p>'+esc(c.detail)+'</p>';
   return c.link?'<a class="carditem" href="'+esc(c.link)+'" target="_blank" rel="noreferrer">'+inner+'</a>'
                :'<div class="carditem'+(i===sel?" sel":"")+'" data-i="'+i+'">'+inner+'</div>';}).join("");
 document.querySelectorAll("[data-i]").forEach(function(e){e.onclick=function(){sel=+e.dataset.i;render();};});
 const d=document.getElementById("detail");
 if(sel>=0&&data.cards[sel]){const c=data.cards[sel];
   d.innerHTML="<strong>"+esc(t("detail"))+": "+esc(c.title)+"</strong><br>"+esc(c.sub)+" · "+esc(c.value)+"<br>"+esc(c.detail);}
 else d.textContent=t("detail_hint");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=t(e.dataset.i18n);});
 document.getElementById("search").placeholder=t("search_ph");
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 render();}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1899-lang",lang);apply();};});
let timer=null;
document.getElementById("search").addEventListener("input",function(e){query=e.target.value.trim().toLowerCase();
 clearTimeout(timer);timer=setTimeout(function(){fetch("/api/catalog?q="+encodeURIComponent(query)).then(function(r){return r.json();}).then(function(d){data=d;render();});},180); render();});
document.getElementById("run").onclick=async function(){try{
  const r=await fetch("/api/search",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
  if(!r.ok)throw 0; const d=await r.json(); if(d.cards){data=d;sel=-1;filterBadge="";} render();
  document.getElementById("msg").textContent=t("ok")+(d.count!==undefined?" ("+d.count+")":"");}
 catch(e){document.getElementById("msg").textContent=t("err");}};
fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});
document.getElementById("input").value="{\n  \"query\": \"coffee\",\n  \"lang\": \"\"\n}";
apply();
</script></body></html>
"##;
