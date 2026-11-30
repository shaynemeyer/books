/* Contents sidebar, link scrolling, progress bar and back-to-top for book pages. */
(()=>{
const toc=document.getElementById('toc');
const links=[...document.querySelectorAll('#toc a[href^="#"]:not(.toc-home)')];
const map=new Map(links.map(a=>[a.getAttribute('href').slice(1),a]));
const obs=new IntersectionObserver(es=>{es.forEach(e=>{if(e.isIntersecting){const a=map.get(e.target.id);if(a){links.forEach(l=>l.classList.remove('active'));a.classList.add('active');const r=a.getBoundingClientRect(),t=toc.getBoundingClientRect();if(r.top<t.top+40||r.bottom>t.bottom-40)toc.scrollTop+=r.top-t.top-t.height/3;}}})},{rootMargin:'0px 0px -70% 0px'});
document.querySelectorAll('main [id]').forEach(h=>{if(map.has(h.id))obs.observe(h)});
const menu=document.getElementById('menu');
menu.onclick=()=>{const o=toc.classList.toggle('open');menu.setAttribute('aria-expanded',o);menu.textContent=o?'Close':'Contents'};
function go(id,push){const el=document.getElementById(id);if(!el)return;
 const y=()=>el.getBoundingClientRect().top+scrollY;
 const reduce=matchMedia('(prefers-reduced-motion: reduce)').matches;
 scrollTo({top:y(),behavior:reduce?'auto':'smooth'});
 let last=-1,still=0;const settle=()=>{if(Math.abs(scrollY-last)<1){if(++still>4){if(Math.abs(el.getBoundingClientRect().top)>2)scrollTo({top:y(),behavior:'auto'});return;}}else still=0;last=scrollY;requestAnimationFrame(settle)};requestAnimationFrame(settle);
 if(push)history.pushState(null,'','#'+id);
 const a=map.get(id);if(a){links.forEach(l=>l.classList.remove('active'));a.classList.add('active');}}
document.addEventListener('click',e=>{const a=e.target.closest('a[href^="#"]');if(!a||e.metaKey||e.ctrlKey)return;const id=decodeURIComponent(a.getAttribute('href').slice(1));if(!id)return;
 e.preventDefault();toc.classList.remove('open');menu.textContent='Contents';menu.setAttribute('aria-expanded','false');go(id,true);});
addEventListener('popstate',()=>go(location.hash.slice(1),false));
if(location.hash)addEventListener('load',()=>go(location.hash.slice(1),false));
const bar=document.getElementById('progress'),toTop=document.getElementById('totop');
addEventListener('scroll',()=>{const h=document.documentElement;const p=h.scrollTop/(h.scrollHeight-h.clientHeight);bar.style.transform='scaleX('+p+')';toTop.classList.toggle('show',h.scrollTop>innerHeight)},{passive:true});
toTop.onclick=()=>{history.pushState(null,'',location.pathname);scrollTo({top:0,behavior:'smooth'})};
})();
