//! Interface-objeto: fichário catalográfico de biblioteca — móvel de
//! madeira com gavetinhas, porta-etiquetas de latão e fichas pautadas
//! com furo de argola, carimbadas com as etiquetas propostas.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 659 — Etiquetador Automático</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#2e2118;min-height:100vh;
background:repeating-linear-gradient(90deg,#4a3421 0 90px,#43301e 90px 92px)}
header{text-align:center;color:#f4ecd9;padding:22px 10px 4px}
h1{margin:0;font-size:34px;letter-spacing:1px}
.sub{color:#d8c49a;margin:5px 0 0;font-style:italic}
.movel{max-width:1080px;margin:16px auto;padding:18px;border:6px solid #33220f;border-radius:8px;
background:linear-gradient(#7a552f,#6b4826);box-shadow:0 18px 34px #000a,inset 0 2px 0 #a97c4c}
.gavetas{display:grid;grid-template-columns:repeat(6,1fr);gap:10px}
@media(max-width:820px){.gavetas{grid-template-columns:repeat(3,1fr)}}
.gaveta{background:linear-gradient(#8a6238,#77522c);border:3px solid #4c3319;border-radius:5px;
padding:10px 6px 12px;text-align:center;box-shadow:inset 0 2px 0 #b98c58,inset 0 -8px 12px #0005;
cursor:pointer;color:#f4ecd9}
.gaveta:hover{filter:brightness(1.08)}
.gaveta.aberta{background:linear-gradient(#5d3f20,#4c3319);transform:translateY(3px)}
.placa{display:block;background:linear-gradient(#e8d9ae,#cdb37c);color:#3a2a14;border:2px solid #8a6d35;
border-radius:3px;padding:3px 2px;font-variant:small-caps;font-weight:bold;font-size:14px;
box-shadow:inset 0 0 0 2px #f4ecd966}
.puxador{width:44px;height:13px;margin:10px auto 4px;border:3px solid #b08d4f;border-top:none;
border-radius:0 0 22px 22px}
.gaveta .qtd{font-size:12px;color:#e6d3a8}
main{max-width:1080px;margin:0 auto;padding:2px 14px 40px;display:grid;
grid-template-columns:1.3fr .7fr;gap:16px}
@media(max-width:820px){main{grid-template-columns:1fr}}
.fichas{display:flex;flex-direction:column;gap:14px}
.ficha{position:relative;background:repeating-linear-gradient(#fffdf2 0 27px,#d9e2ee 27px 28px);
border:1px solid #c9bfa4;border-radius:4px;padding:14px 18px 14px 44px;
box-shadow:3px 4px 0 #0006}
.ficha::before{content:"";position:absolute;left:14px;top:50%;width:16px;height:16px;
margin-top:-8px;border-radius:50%;background:#4a3421;box-shadow:inset 0 2px 4px #000}
.ficha h3{margin:0 0 2px;font-size:19px}
.ficha .meta{color:#7a6a4d;font-size:13px;font-style:italic}
.carimbos{margin:8px 0 2px}
.carimbo{display:inline-block;border:2.5px solid #8a3b2e;color:#8a3b2e;border-radius:4px;
padding:1px 9px;margin:0 7px 7px 0;font-variant:small-caps;font-weight:bold;letter-spacing:1px;
transform:rotate(-2deg);background:#fff8}
.carimbo.glossario{border-color:#2e6b4f;color:#2e6b4f;transform:rotate(1.5deg)}
.carimbo.palavra-chave{border-color:#3a5a8a;color:#3a5a8a;transform:rotate(-1deg)}
.just{font-size:13.5px;color:#4a3b28;margin:2px 0}
.chaves{font-size:13px;color:#6a5a40}
.painel{background:#f7efdb;border:3px solid #4c3319;border-radius:6px;padding:16px;
box-shadow:4px 4px 0 #0006;height:fit-content}
.painel h2{margin-top:0;font-variant:small-caps}
textarea{width:100%;min-height:170px;font-family:ui-monospace,monospace;font-size:12px;
border:2px solid #8a6d35;border-radius:5px;background:#fffdf2;padding:8px}
button{background:#4c3319;color:#f4ecd9;border:2px solid #b08d4f;border-radius:5px;
padding:8px 16px;font:inherit;cursor:pointer}
button:hover{background:#64441f}
.nota{font-size:13px;color:#6a5a40}
</style></head><body>
<header><h1>🗄️ Etiquetador Automático</h1>
<p class="sub">ARA 659 · fichário catalográfico — etiqueta pelo conteúdo, não pelo nome · 127.0.0.1:6590</p></header>
<section class="movel" aria-label="Fichário de madeira com gavetinhas por etiqueta">
<div class="gavetas" id="gavetas"></div>
</section>
<main>
<section class="fichas" id="fichas" aria-label="Fichas catalográficas"></section>
<aside class="painel">
<h2>Catalogar outros arquivos</h2>
<p class="nota">Cole um JSON com <code>arquivos</code> (nome + texto), e se quiser
<code>glossario</code> (suas etiquetas e termos, peso maior) e
<code>confirmadas</code> (etiquetas que você confirmou — o fichário aprende
os termos). Análise 100% local; nada sai da máquina.</p>
<textarea id="entrada" aria-label="JSON de arquivos"></textarea>
<p><button id="catalogar">Puxar a gaveta e catalogar</button></p>
<div id="resultado"></div>
</aside>
</main>
<script>
let dados=null,filtro=null;
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
function desenhar(){
 const gav=document.getElementById('gavetas');
 gav.innerHTML=dados.por_etiqueta.map(p=>
  '<div class="gaveta'+(filtro===p.etiqueta?' aberta':'')+'" data-e="'+esc(p.etiqueta)+'" role="button" tabindex="0">'+
  '<span class="placa">'+esc(p.etiqueta)+'</span><div class="puxador"></div>'+
  '<span class="qtd">'+p.arquivos+' ficha(s)</span></div>').join('')+
  '<div class="gaveta'+(filtro===null?' aberta':'')+'" data-e="" role="button" tabindex="0">'+
  '<span class="placa">todas</span><div class="puxador"></div>'+
  '<span class="qtd">'+dados.total_arquivos+' arquivo(s)</span></div>';
 gav.querySelectorAll('.gaveta').forEach(g=>{
  const abrir=()=>{filtro=g.dataset.e||null;desenhar()};
  g.onclick=abrir;g.onkeydown=e=>{if(e.key==='Enter'||e.key===' ')abrir()};
 });
 const lista=dados.arquivos.filter(f=>!filtro||f.etiquetas.some(e=>e.nome===filtro));
 document.getElementById('fichas').innerHTML=lista.map(f=>
  '<article class="ficha"><h3>'+esc(f.nome)+'</h3>'+
  '<div class="meta">'+f.palavras+' palavras lidas do conteúdo</div>'+
  '<div class="carimbos">'+(f.etiquetas.map(e=>
   '<span class="carimbo '+esc(e.fonte)+'">'+esc(e.nome)+' · '+e.confianca+'%</span>').join('')||
   '<span class="carimbo">sem etiqueta</span>')+'</div>'+
  f.etiquetas.map(e=>'<p class="just"><b>'+esc(e.nome)+'</b> ('+esc(e.fonte)+'): '+
   esc(e.justificativa)+'</p>').join('')+
  '<p class="chaves">palavras-chave: '+f.palavras_chave.map(c=>esc(c.termo)+' ×'+c.ocorrencias).join(' · ')+'</p>'+
  '</article>').join('')||'<article class="ficha">Nenhuma ficha nesta gaveta.</article>';
}
function mostrar(d){dados=d;filtro=null;desenhar();
 document.getElementById('resultado').innerHTML='<p>✅ '+d.total_arquivos+' arquivo(s), '+
 d.total_etiquetas+' etiqueta(s), '+d.sem_etiqueta+' sem etiqueta, '+
 d.termos_aprendidos+' termo(s) aprendido(s) para o glossário.</p>';
}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('catalogar').onclick=async()=>{
 const r=await fetch('/api/etiquetar',{method:'POST',
  headers:{'content-type':'application/json'},
  body:document.getElementById('entrada').value});
 const d=await r.json();
 if(d.erro){document.getElementById('resultado').innerHTML='<p>⚠️ '+esc(d.erro)+'</p>';return}
 mostrar(d);
};
</script></body></html>
"##;
