/* Light/dark toggle. Pages follow the system setting until the reader picks a theme; the choice is remembered. */
(()=>{
const root=document.documentElement,mq=matchMedia('(prefers-color-scheme: dark)');
const cur=()=>root.dataset.theme||(mq.matches?'dark':'light');
const btns=[...document.querySelectorAll('.theme-toggle')];
const sync=()=>{const dark=cur()==='dark',label=dark?'Switch to light mode':'Switch to dark mode';
 btns.forEach(b=>{b.setAttribute('aria-label',label);b.title=label})};
btns.forEach(b=>b.addEventListener('click',()=>{const t=cur()==='dark'?'light':'dark';root.dataset.theme=t;
 try{localStorage.setItem('theme',t)}catch(e){}sync()}));
mq.addEventListener('change',sync);sync();
})();
