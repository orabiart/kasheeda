// Preview: joined Arabic words from the Qalam glyph data (private data, do not publish).
// Joining logic ported from Qalam-Portable app/index.html (gline + dts).
// usage: node scripts/qalam_word_preview.mjs naskh "كتاب" "قلم" > out.svg
import fs from "fs";
import vm from "vm";
const src = fs.readFileSync(new URL("../crates/brush/data/qalam_glyphs.js", import.meta.url), "utf8");
const GL = vm.runInNewContext(src + ";GL");
const FAM={'ا':'ا','أ':'ا','إ':'ا','آ':'ا','ب':'ب','ت':'ب','ث':'ب','ج':'ج','ح':'ج','خ':'ج','د':'د','ذ':'د','ر':'ر','ز':'ر','س':'س','ش':'س','ص':'ص','ض':'ص','ط':'ط','ظ':'ط','ع':'ع','غ':'ع','ف':'ف','ق':'ق','ك':'ك','ل':'ل','م':'م','ن':'ن','ه':'ه','ة':'ه','و':'و','ؤ':'و','ي':'ي','ى':'ي','ئ':'ي'};
const DOT={'ب':'b1','ت':'a2','ث':'a3','ن':'a1','ي':'b2','ج':'c1','خ':'a1','ذ':'a1','ز':'a1','ش':'a3','ض':'a1','ظ':'a1','غ':'a1','ف':'a1','ق':'a2','ة':'a2'};
const NJ='ادذرزوأإآؤةى', HZ='اأإآ';
const dual=t=>t=='لا'?0:!NJ.includes(t);
function pf(st,fam,key){let F=st[fam]&&st[fam][key];if(!F&&fam=='ن'&&st['ب'][key])F=st['ب'][key];
  if(!F){for(const q of {m:'mifn',i:'ifmn',f:'fnim',n:'nifm'}[key]){F=st[fam]&&st[fam][q];if(F)break}}return F}
function pts(ds){const out=[];for(const d of ds){const t=d.match(/[A-Za-z]|-?[\d.]+(?:e-?\d+)?/g);let i=0,c,cx=0,cy=0;const n=()=>parseFloat(t[i++]);
  while(i<t.length){if(/[A-Za-z]/.test(t[i]))c=t[i++];if(c=="M"||c=="L"){cx=n();cy=n();out.push([cx,cy])}else if(c=="C"){const a=[n(),n(),n(),n(),n(),n()];for(let k=1;k<=40;k++){const u=k/40,v=1-u;out.push([v*v*v*cx+3*v*v*u*a[0]+3*v*u*u*a[2]+u*u*u*a[4],v*v*v*cy+3*v*v*u*a[1]+3*v*u*u*a[3]+u*u*u*a[5]])}cx=a[4];cy=a[5]}else i++}}return out}
// join points measured in the baseline band: entry = right-most ink, exit = left-most ink
function joinX(F){if(F.jx)return F.jx;const p=pts(F.d).filter(q=>q[1]>=-6&&q[1]<=1.5);
  F.jx={entry:p.length?Math.max(...p.map(q=>q[0])):F.w,exit:p.length?Math.min(...p.map(q=>q[0])):0};return F.jx}
function layout(st,word,ov=1.5){const a=[...word].filter(c=>FAM[c]),t=[];
  for(let i=0;i<a.length;i++){if(a[i]=='ل'&&HZ.includes(a[i+1]||'-')){t.push('لا');i++}else t.push(a[i])}
  let cur=0,it=[];
  t.forEach((ch,i)=>{const fam=ch=='لا'?'لا':FAM[ch],pj=i>0&&dual(t[i-1]),nj=dual(ch)&&i<t.length-1,
    key=pj&&nj?'m':pj?'f':nj?'i':'n',F=pf(st,fam,key);if(!F)return;const x=cur-(pj?joinX(F).entry:F.w);it.push({F,x,ch,key});cur=x+(nj?joinX(F).exit+ov:-3)});
  const mn=it.reduce((m,o)=>Math.min(m,o.x),0);return{it,W:-mn}}
function dots(o,r){const sp=DOT[o.ch];if(!sp)return[];const n=+sp[1],{w,t,b}=o.F,g=3;let pts=[];
  const hx=(o.key=='n'||o.key=='f')&&'فق'.includes(o.ch)?.78*w:.5*w;
  if(sp[0]=='a'){const y=(o.ch=='ن'&&(o.key=='n'||o.key=='f'))?t+.3*(b-t):(o.ch=='ظ'?t+.4*(b-t):t-g-r);
    pts=n==1?[[hx,y]]:n==2?[[hx-1.3*r,y],[hx+1.3*r,y]]:[[hx-1.3*r,y],[hx+1.3*r,y],[hx,y-2*r]]}
  else if(sp[0]=='b'){const y=b+g+r;pts=n==1?[[hx,y]]:[[hx-1.3*r,y],[hx+1.3*r,y]]}
  else pts=[[hx,t+.58*(b-t)]];
  return pts.map(p=>`M${o.x+p[0]},${p[1]-r}L${o.x+p[0]+r},${p[1]}L${o.x+p[0]},${p[1]+r}L${o.x+p[0]-r},${p[1]}Z`)}
const [style,...words]=process.argv.slice(2);const st=GL[style];const K=3,rowH=230,pad=30;
let body="",maxW=0;
words.forEach((w,i)=>{const L=layout(st,w);maxW=Math.max(maxW,L.W);
  body+=`<g transform="translate(${L.W*K+pad},${pad+rowH*i+150}) scale(${K})" fill="#14110d">`;
  L.it.forEach(o=>o.F.d.forEach(d=>{body+=`<path transform="translate(${o.x},0)" d="${d}"/>`}));
  L.it.forEach(o=>dots(o,style=="thuluth"?3.5:3.1).forEach(d=>{body+=`<path d="${d}"/>`}));
  body+=`<line x1="${-L.W}" x2="0" y1="0" y2="0" stroke="#c33" stroke-width=".25" opacity=".5"/></g>`});
console.log(`<svg xmlns="http://www.w3.org/2000/svg" width="${maxW*K+2*pad}" height="${rowH*words.length+2*pad}"><rect width="100%" height="100%" fill="#faf5ea"/>${body}</svg>`);
