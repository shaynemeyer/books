/* Reading options on book pages: hide the contents sidebar and switch to a wide page.
   Choices are remembered; the head script applies them before first paint. */
(()=>{
const root=document.documentElement;
const opts={
 toc:{attr:'toc',on:'hidden',btn:'.toc-toggle',labels:['Hide contents','Show contents']},
 width:{attr:'width',on:'wide',btn:'.width-toggle',labels:['Use wide layout','Use standard layout']},
};
function sync(o){const on=root.dataset[o.attr]===o.on;document.querySelectorAll(o.btn).forEach(b=>{
 const l=o.labels[on?1:0];b.setAttribute('aria-label',l);b.title=l;b.setAttribute('aria-pressed',String(on))})}
function toggle(o){const on=root.dataset[o.attr]!==o.on;
 if(on)root.dataset[o.attr]=o.on;else delete root.dataset[o.attr];
 try{on?localStorage.setItem(o.attr,o.on):localStorage.removeItem(o.attr)}catch(e){}sync(o)}
Object.values(opts).forEach(o=>{document.querySelectorAll(o.btn).forEach(b=>b.addEventListener('click',()=>toggle(o)));sync(o)});
addEventListener('keydown',e=>{if(e.key!=='\\'||e.metaKey||e.ctrlKey||e.altKey)return;
 const t=e.target;if(t.isContentEditable||/^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName))return;
 if(matchMedia('(min-width: 1001px)').matches){e.preventDefault();toggle(opts.toc)}});
})();
