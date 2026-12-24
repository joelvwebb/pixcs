const v=document.querySelector('.hero video'),b=document.querySelector('.still');
if(v){const name=()=>b.textContent=v.paused?'Play the film':'Stop the film';v.onplay=v.onpause=name;b.hidden=false;b.onclick=()=>v.paused?v.play():v.pause();if(matchMedia('(prefers-reduced-motion:reduce)').matches)name();else v.play().catch(name)}
const d=document.querySelector('dialog');
if(d){for(const s of document.querySelectorAll('[data-big]'))s.onclick=()=>{const i=d.querySelector('img');i.src=s.dataset.big;i.alt=s.querySelector('img').alt;d.querySelector('p').textContent=i.alt;d.showModal()};d.onclick=e=>{if(e.target==d)d.close()}}
for(const p of document.querySelectorAll('pre')){const t=p.textContent,c=document.createElement('button');c.textContent='Copy';c.onclick=async()=>{try{await navigator.clipboard.writeText(t);c.textContent='Copied'}catch{getSelection().selectAllChildren(p);c.textContent='Press Ctrl+C'}setTimeout(()=>c.textContent='Copy',2000)};p.append(c)}
