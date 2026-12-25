// Finds what changed between two pictures of the same thing, such as two screenshots, and writes it as a list for
// <diff-version changes="...">. Run by scripts/read-pictures.sh in the browser the skill already uses.
//
// It sees dots, not things. So it lines the rows of the two pictures up the way a text diff lines up lines, finds the
// things on them as patches of dots that differ from their neighbours, and measures. It leaves every name empty, with a
// hint: naming takes somebody who can look.
(function () {
function read(A,B,opt={}){opt={row:9,...opt};const scale=opt.scale||1;
 const P=I=>new Uint32Array(I.data.buffer),pa=P(A),pb=P(B),wa=A.width,wb=B.width,ha=A.height,hb=B.height,w=Math.min(wa,wb),X0=opt.x0||0
 const near=(p,q,t=14)=>Math.abs((p&255)-(q&255))<=t&&Math.abs((p>>8&255)-(q>>8&255))<=t&&Math.abs((p>>16&255)-(q>>16&255))<=t
 const hash=(p,W,h,x)=>{const o=new Uint32Array(h);for(let y=0;y<h;y++){let v=2166136261;for(let i=0,k=y*W+x;i<w;i++,k++)v=Math.imul(v^(p[k]&0xf8f8f8),16777619);o[y]=v}return o}
 // Different widths, or cropped differently: slide sideways to where the busy columns agree.
 const cols=(p,W,h)=>{const o=new Float32Array(W);for(let y=0;y<h;y+=2)for(let x=1;x<W;x++)if(!near(p[y*W+x],p[y*W+x-1],30))o[x]++;return o},ga=cols(pa,wa,ha),gb=cols(pb,wb,hb),R=wa===wb?24:Math.abs(wa-wb)+24
 let slide=0,low=1/0;for(let d=-R;d<=R;d++){let e=0,n=0;for(let x=Math.max(0,-d);x<wa&&x+d<wb;x++){e+=Math.abs(ga[x]-gb[x+d]);n++}e=n>w*.6?e/n+Math.abs(d)*1e-4:1/0;if(e<low){low=e;slide=d}}if(opt.slide!==undefined)slide=opt.slide;
 const xa=Math.max(0,-slide),xb=Math.max(0,slide),W0=Math.min(wa-xa,wb-xb)
 // How noisy are these? Saved as JPEG, two copies of the same thing are never quite the same dots.
 const jumpy=(p,W,h)=>{let a=0,b=0;for(let y=8;y<h;y+=3)for(let x=8;x<W;x+=3){const d=Math.abs((p[y*W+x]>>8&255)-(p[y*W+x-1]>>8&255));if(d>0){b++;if(d<7)a++}}return b?a/b:0},soft=opt.soft??(jumpy(pa,wa,ha)>.55||jumpy(pb,wb,hb)>.55),TOL=soft?46:14
 // Line the rows up, the way a text diff lines up lines.
 const lines=(l,r)=>{ // l..r: columns of the shared window
  const hash=(p,W,h,x)=>{const o=new Uint32Array(h);for(let y=0;y<h;y++){let v=2166136261;for(let i=l,k=y*W+x+l;i<r;i++,k++)v=Math.imul(v^(p[k]&0xf8f8f8),16777619);o[y]=v}return o},N=24,desc=(p,W,h,x)=>{const o=new Float32Array(h*N*2);for(let y=0;y<h;y++)for(let b=0;b<N;b++){const u=l+Math.floor((r-l)*b/N),v=Math.max(u+1,l+Math.floor((r-l)*(b+1)/N));let m=0,g=0;for(let i=u;i<v;i++){const c=p[y*W+x+i]>>8&255;m+=c;if(i)g+=Math.max(0,Math.abs(c-(p[y*W+x+i-1]>>8&255))-12)}o[(y*N+b)*2]=m/(v-u);o[(y*N+b)*2+1]=g/(v-u)}return o}
  const Ra=hash(pa,wa,ha,xa),Rb=hash(pb,wb,hb,xb),Da=soft&&desc(pa,wa,ha,xa),Db=soft&&desc(pb,wb,hb,xb)
  // The same row in the same place, give or take a hair, is the same row.
  if(!soft)for(let y=0;y<Math.min(ha,hb);y++){if(Ra[y]===Rb[y])continue;let ok=true;for(let i=l;i<r&&ok;i++)ok=near(pa[y*wa+xa+i],pb[y*wb+xb+i],10);if(ok)Rb[y]=Ra[y]}
  const eq=(i,j)=>{if(Ra[i]===Rb[j])return true;if(!soft)return false;for(let k=0;k<N*2;k++)if(Math.abs(Da[i*N*2+k]-Db[j*N*2+k])>opt.row)return false;return true}
  // A row with something on it says more about where we are than one that only repeats the row above it, such as blank
  // paper. Without this a page of a few lines is lined up by its white space.
  const filler=new Set();for(const[Q,h]of[[Ra,ha],[Rb,hb]])for(let y=1;y<h;y++)if(Q[y]===Q[y-1])filler.add(Q[y]);const worth=i=>soft||filler.has(Ra[i])?1:4
  let top=0,ea=ha,eb=hb;while(top<ea&&top<eb&&eq(top,top))top++;while(ea>top&&eb>top&&eq(ea-1,eb-1)){ea--;eb--}
  const n=ea-top,m=eb-top,E=new Uint8Array(n*m),L=new Uint16Array((n+1)*(m+1)),at=(i,j)=>i*(m+1)+j;for(let i=n-1;i>=0;i--)for(let j=m-1;j>=0;j--){const e=eq(top+i,top+j);E[i*m+j]=e;L[at(i,j)]=e?L[at(i+1,j+1)]+worth(top+i):Math.max(L[at(i+1,j)],L[at(i,j+1)])}
  let H=[],i=0,j=0;const push=(a0,a1,b0,b1)=>{const l=H.at(-1);if(l&&a0-l[1]<=6&&b0-l[3]<=6){l[1]=a1;l[3]=b1}else H.push([a0,a1,b0,b1])};while(i<n||j<m){const i0=i,j0=j;while(i<n||j<m){if(i<n&&j<m&&E[i*m+j])break;if(j<m&&(i===n||L[at(i,j+1)]>=L[at(i+1,j)]))j++;else i++}if(i>i0||j>j0)push(top+i0,top+i,top+j0,top+j);while(i<n&&j<m&&E[i*m+j]){i++;j++}}
  // How much of what is on the first is still on the second. Blank paper is on everything, so it does not count.
  const says=y=>!filler.has(Ra[y]);let all=0,lost=0;for(let y=0;y<ha;y++)all+=says(y);for(const h of H)for(let y=h[0];y<h[1];y++)lost+=says(y);return{H,eq,l,r,kept:all?1-lost/all:1}}
 // Find the things in a picture: dots that differ from their neighbours, joined up when they are close.
 // Screens with twice the dots have twice the room between words, so how far apart still counts as joined goes by the
 // size of the smallest lettering: headings and buttons are big on any screen.
 function things(p,W,h,k=1){const M=new Uint8Array(W*h);for(let y=0;y<h;y++)for(let x=0;x<W;x++){const k=y*W+x;if(x+1<W&&!near(p[k],p[k+1],TOL)){M[k]=M[k+1]=1}if(y+1<h&&!near(p[k],p[k+W],TOL)){M[k]=M[k+W]=1}}
  const J=M.slice();for(let y=0;y<h;y++){let l=-99;for(let x=0;x<W;x++)if(M[y*W+x]){if(x-l>1&&x-l<=9*k)J.fill(1,y*W+l,y*W+x);l=x}}for(let x=0;x<W;x++){let l=-99;for(let y=0;y<h;y++)if(M[y*W+x]){if(y-l>1&&y-l<=3*k)for(let t=l;t<y;t++)J[t*W+x]=1;l=y}}
  const id=new Int32Array(W*h),out=[],st=[];for(let s=0;s<J.length;s++){if(!J[s]||id[s])continue;const o={x0:W,y0:h,x1:0,y1:0,ink:0,id:out.length+1};id[s]=o.id;st.push(s);while(st.length){const k=st.pop(),x=k%W,y=k/W|0;if(M[k]){o.ink++;if(x<o.x0)o.x0=x;if(x>o.x1)o.x1=x;if(y<o.y0)o.y0=y;if(y>o.y1)o.y1=y}for(let dy=-1;dy<2;dy++)for(let dx=-1;dx<2;dx++){const X=x+dx,Y=y+dy,q=Y*W+X;if(X>=0&&Y>=0&&X<W&&Y<h&&J[q]&&!id[q]){id[q]=o.id;st.push(q)}}}o.w=o.x1-o.x0+1;o.h=o.y1-o.y0+1;out.push(o)}
  return out.filter(o=>o.ink>6)}
 const lettering=T=>{const t=T.filter(o=>o.h>=6&&o.h<=70&&o.w>o.h*1.6&&o.w<o.h*30).map(o=>o.h).sort((a,b)=>a-b);return t.length>4?t[t.length>>2]:11},Ta1=things(pa,wa,ha),dense=scale>1||lettering(Ta1)>=20?2:1,Ta=dense>1?things(pa,wa,ha,dense):Ta1,Tb=things(pb,wb,hb,dense),hex=v=>'#'+[v&255,v>>8&255,v>>16&255].map(x=>x.toString(16).padStart(2,'0')).join('')
 const lum=(p,k)=>((p[k]&255)+2*(p[k]>>8&255)+(p[k]>>16&255))/4,avg=(p,W,x,y)=>{let s=0;for(let j=-1;j<2;j++)for(let i=-1;i<2;i++)s+=lum(p,Math.max(0,Math.min(p.length-1,(y+j)*W+x+i)));return s/9},still=(a,b)=>{const dx=xb-xa,x0=Math.min(a.x0,b.x0-dx),x1=Math.max(a.x1,b.x1-dx),n=Math.max(a.h,b.h);// Stretch by stretch, so one new word in a long line is not drowned by the rest of it.
  const wide=90*dense;let worst=0;for(let s=x0;s<=x1;s+=wide){let bad=0,t=0;for(let y=0;y<n;y++)for(let x=s;x<=Math.min(x1,s+wide-1);x++){if(x<1||x+dx<1||x>=wa-1||x+dx>=wb-1)continue;t++;bad+=Math.abs(avg(pa,wa,x,a.y0+y)-avg(pb,wb,x+dx,b.y0+y))>22}if(t>n*12)worst=Math.max(worst,bad/t)}return worst<.02}
 const same=(a,b)=>{if(a.w!==b.w||a.h!==b.h)return 0;let g=0;for(let y=0;y<a.h;y++)for(let x=0;x<a.w;x++)g+=near(pa[(a.y0+y)*wa+a.x0+x],pb[(b.y0+y)*wb+b.x0+x],soft?70:26);return g/(a.w*a.h)}
 // What colour is it, and what is it on?
 const paint=(p,W,o)=>{const c=new Map();for(let y=o.y0;y<=o.y1;y++)for(let x=o.x0;x<=o.x1;x++){const v=p[y*W+x]&0xffffff;c.set(v,(c.get(v)||0)+1)}const s=[...c].sort((a,b)=>b[1]-a[1]),bg=s[0][0],far=v=>Math.abs((v&255)-(bg&255))+Math.abs((v>>8&255)-(bg>>8&255))+Math.abs((v>>16&255)-(bg>>16&255));let ink=null,bv=0;for(const[v,n]of s.slice(0,40)){const q=far(v)*Math.sqrt(n);if(q>bv){bv=q;ink=v}}return{bg:hex(bg),ink:ink===null?null:hex(ink)}}
 const shape=(a,b)=>{if(Math.abs(a.w-b.w)>1||Math.abs(a.h-b.h)>1)return 0;const f=(p,W,o)=>{const q=paint(p,W,o),k=parseInt(q.bg.slice(5)+q.bg.slice(3,5)+q.bg.slice(1,3),16);return(x,y)=>near(p[(o.y0+y)*W+o.x0+x],k,40)},u=f(pa,wa,a),v=f(pb,wb,b),hh=Math.min(a.h,b.h),ww=Math.min(a.w,b.w);let g=0;for(let y=0;y<hh;y++)for(let x=0;x<ww;x++)g+=u(x,y)===v(x,y);return g/(hh*ww)}
 const box=o=>[o.x0,o.y0,o.w,o.h]
 function changes({H,eq,l,r}){const out=[],inS=(o,x)=>o.x1-x>=l&&o.x0-x<r
  for(const[a0,a1,b0,b1]of H){
   const row=(p,W,x,y)=>y>=0&&y*W<p.length?p.subarray(y*W+x+l,y*W+x+r):null,like=(u,v)=>{if(!u||!v)return false;let bad=0;for(let i=0;i<u.length;i++)if(!near(u[i],v[i],soft?24:10)&&++bad>u.length*.004)return false;return true},rep=(p,W,x,s,e)=>{for(let y=s;y<e;y++)if(!like(row(p,W,x,y),row(p,W,x,s-1))&&!like(row(p,W,x,y),row(p,W,x,e)))return false;return e>s}
   if(a0===a1&&rep(pb,wb,xb,b0,b1)){out.push({what:'more space',by:b1-b0,a:[l+xa,a0,r-l,0],b:[l+xb,b0,r-l,b1-b0]});continue}if(b0===b1&&rep(pa,wa,xa,a0,a1)){out.push({what:'less space',by:a1-a0,a:[l+xa,a0,r-l,a1-a0],b:[l+xb,b0,r-l,0]});continue}
   const off=[b0-a0,b1-a1],big=(o,h)=>o.h>h*.5&&o.h>120,ca=Ta.filter(o=>inS(o,xa)&&o.y1>=a0&&o.y0<a1&&!big(o,ha)),cb=Tb.filter(o=>inS(o,xb)&&o.y1>=b0&&o.y0<b1&&!big(o,hb))
   // A whole block that wasn't there before, or isn't now, is one change.
   const whole=(all,k,p,W,s,e)=>{const well=all.filter(o=>Math.min(o.y1,e-1)-Math.max(o.y0,s)>=2),cs=well.length?well:all;const x0=Math.min(...cs.map(o=>o.x0)),y0=Math.max(s,Math.min(...cs.map(o=>o.y0))),x1=Math.max(...cs.map(o=>o.x1)),y1=Math.min(e-1,Math.max(...cs.map(o=>o.y1)));out.push({what:k==='b'?'new':'gone',[k]:[x0,y0,x1-x0+1,y1-y0+1],shift:b0-a0,room:e-s,under:Ta.some(o=>o.y0>=a1-1)&&Tb.some(o=>o.y0>=b1-1),parts:cs.length})}
   if(a1-a0<=2&&cb.length){whole(cb,'b',pb,wb,b0,b1);continue}if(b1-b0<=2&&ca.length){whole(ca,'a',pa,wa,a0,a1);continue}
   const dxy=(a,b)=>{const dx=b.x0-xb-(a.x0-xa),d=off.map(f=>b.y0-a.y0-f);return[dx,Math.abs(d[0])<=Math.abs(d[1])?d[0]:d[1]]}
   const pairs=[];for(const a of ca)for(const b of cb){const s=same(a,b);if(s>(soft?.95:.985)){const[dx,dy]=dxy(a,b);pairs.push([Math.abs(dx)+Math.abs(dy),a,b,dx,dy])}}pairs.sort((x,y)=>x[0]-y[0]);for(const[,a,b,dx,dy]of pairs){if(a.u||b.u)continue;a.u=b.u=1;if(Math.hypot(dx,dy)>(soft?1.5:0))out.push({what:'moved',by:[dx,dy],a:box(a),b:box(b)})}
   const rest=[];for(const a of ca)for(const b of cb){if(a.u||b.u)continue;const[,dy]=dxy(a,b),X=Math.min(a.x1,b.x1-xb+xa)-Math.max(a.x0,b.x0-xb+xa),Y=Math.min(a.h,b.h)-Math.abs(dy);if(X>0&&Y>Math.min(a.h,b.h)*.4)rest.push([X*Y/Math.max(a.w*a.h,b.w*b.h),a,b])}rest.sort((x,y)=>y[0]-x[0])
   if(soft)for(const[,a,b]of rest)if(!a.u&&!b.u&&still(a,b))a.u=b.u=1
   const bits=(a,b)=>{const m=[];for(let y=0;y<a.h;y++)for(let x=0;x<a.w;x++)if(!near(pa[(a.y0+y)*wa+a.x0+x],pb[(b.y0+y)*wb+b.x0+x],soft?60:16))m.push([x,y]);const g=[];for(const[x,y]of m){const c=g.find(c=>x>=c[0]-10&&x<=c[2]+10&&y>=c[1]-4&&y<=c[3]+4);if(c){c[0]=Math.min(c[0],x);c[1]=Math.min(c[1],y);c[2]=Math.max(c[2],x);c[3]=Math.max(c[3],y);c[4]++}else g.push([x,y,x,y,1])}
    for(let k=0;k<g.length;k++)for(let l=k+1;l<g.length;l++){const p=g[k],q=g[l];if(p[0]<=q[2]+10&&q[0]<=p[2]+10&&p[1]<=q[3]+4&&q[1]<=p[3]+4){p[0]=Math.min(p[0],q[0]);p[1]=Math.min(p[1],q[1]);p[2]=Math.max(p[2],q[2]);p[3]=Math.max(p[3],q[3]);p[4]+=q[4];g.splice(l,1);l=k}}return g.filter(c=>c[4]>14&&c[2]-c[0]>2&&c[3]-c[1]>2)}
   const less=[];for(const e of rest){const[q,a,b]=e;if(a.u||b.u||a.w!==b.w||a.h!==b.h||a.w*a.h<1500)continue;const g=bits(a,b);if(!g.length||g.length>6||g.some(c=>(c[2]-c[0])*(c[3]-c[1])>a.w*a.h*.6))continue;a.u=b.u=1;for(const c of g){const o=(t)=>({x0:t.x0+c[0],y0:t.y0+c[1],x1:t.x0+c[2],y1:t.y0+c[3],w:c[2]-c[0]+1,h:c[3]-c[1]+1});less.push([1,o(a),o(b)])}}
   rest.push(...less)
   for(const[q,a,b]of rest){if(a.u||b.u||q<.12)continue;a.u=b.u=1;const u=paint(pa,wa,a),v=paint(pb,wb,b),c={what:'changed',a:box(a),b:box(b)};const far=(p,q)=>[1,3,5].some(i=>Math.abs(parseInt(p.slice(i,i+2),16)-parseInt(q.slice(i,i+2),16))>(soft?26:6));if(shape(a,b)>(soft?.86:a.w===b.w&&a.h===b.h?.8:.93)){c.what='recoloured';if(u.ink&&v.ink&&far(u.ink,v.ink))c.colour=[u.ink,v.ink];if(far(u.bg,v.bg))c.behind=[u.bg,v.bg];if(!c.colour&&!c.behind){if(soft&&shape(a,b)>.985)continue;c.what='changed'}}out.push(c)}
   for(const a of ca)if(!a.u&&a.ink>14)out.push({what:'gone',a:box(a),shift:b0-a0});for(const b of cb)if(!b.u&&b.ink>14)out.push({what:'new',b:box(b),shift:b0-a0});for(const o of[...ca,...cb])delete o.u
   out.push({what:'room',by:off[1]-off[0],shift:off[0],a:[l+xa,a0,r-l,a1-a0],b:[l+xb,b0,r-l,b1-b0]})}
  return out}
 // Things side by side can move on their own, like a menu beside a page. Try the picture whole, then in columns.
 const quiet=[];{const busy=new Uint16Array(W0),span=[ha,hb];for(const[T,x]of[[Ta,xa],[Tb,xb]])for(const o of T)if(!(o.w>W0*.6&&o.h<6))for(let i=Math.max(0,o.x0-x);i<=Math.min(W0-1,o.x1-x);i++)busy[i]++;let s=0;for(let x=0;x<=W0;x++)if(x===W0||busy[x]>2){if(x-s>=14&&s>0&&x<W0)quiet.push((s+x)>>1);s=x+1}}
 const one=lines(0,W0);let out=changes(one),how='whole';const rooms=out.filter(c=>c.what==='room'&&Math.abs(c.by)>=3*dense);out=out.filter(c=>c.what!=='room');if(out.length>1&&quiet.length&&!opt.whole){const e=[0,...quiet,W0],all=[];for(let k=0;k+1<e.length;k++)for(const c of changes(lines(e[k],e[k+1])))if(c.what!=='room'&&!all.some(d=>d.what===c.what&&/space/.test(c.what)&&d.by===c.by&&Math.abs(d.b[1]-c.b[1])<24))all.push(c);if(all.length<out.length){out=all;how=e.length-1+' columns'}}
 // A redesign: hardly a row lines up, but many of the things on it are still there, somewhere else. So match the things
 // themselves, wherever they are. What only slid along with its neighbours is not a change. What changed places is.
 const rearranged=()=>{const some=(T,h)=>T.filter(o=>o.ink>14&&!(o.h>h*.5&&o.h>120)&&!(o.h<=4*dense&&o.w>W0*.6)),as=some(Ta,ha),bs=some(Tb,hb),all=[]
  for(const a of as)for(const b of bs)if(same(a,b)>.985)all.push([Math.abs(a.x0-xa-b.x0+xb)+Math.abs(a.y0-b.y0),a,b]);all.sort((p,q)=>p[0]-q[0]);const met=[],A=new Set(as),B=new Set(bs);for(const[,a,b]of all)if(A.has(a)&&B.has(b)){A.delete(a);B.delete(b);met.push([a,b])}
  const telling=met.filter(([a])=>a.w>=18*dense&&a.h>=6*dense).length;if(telling<4||met.length<Math.min(as.length,bs.length)*.3)return null
  // Things on one line go together. The longest run of lines still in their old order stayed: the others changed places.
  met.sort((p,q)=>p[1].y0-q[1].y0);const lines=[];for(const[a,b]of met){const by=[b.x0-xb-a.x0+xa,b.y0-a.y0],l=lines.find(l=>Math.abs(l.by[0]-by[0])<2&&Math.abs(l.by[1]-by[1])<2&&a.y0-l.a[1]-l.a[3]<16*dense),grow=(u,o)=>{const x=Math.min(u[0],o.x0),y=Math.min(u[1],o.y0);return[x,y,Math.max(u[0]+u[2],o.x1+1)-x,Math.max(u[1]+u[3],o.y1+1)-y]};if(l){l.a=grow(l.a,a);l.b=grow(l.b,b);l.n++}else lines.push({a:box(a),b:box(b),by,n:1})}
  const long=lines.map(()=>1),from=lines.map(()=>-1);lines.forEach((l,i)=>{for(let j=0;j<i;j++)if(lines[j].b[1]<l.b[1]&&lines[j].a[1]<l.a[1]&&long[j]+1>long[i]){long[i]=long[j]+1;from[i]=j}});const stayed=new Set();for(let i=long.indexOf(Math.max(...long));i>=0;i=from[i])stayed.add(lines[i])
  const slid=(o,k)=>{let best=[1/0,0];for(const l of stayed){const d=Math.abs(l[k][1]+l[k][3]/2-o.y0-o.h/2);if(d<best[0])best=[d,l.by[1]]}return best[1]},loose=lines.filter(l=>!stayed.has(l)&&l.b[2]>=18*dense&&l.b[3]>=6*dense),shuffled=loose.filter(l=>Math.abs(l.by[0])<=12*dense),out=loose.filter(l=>!shuffled.includes(l)||shuffled.length<2&&Math.abs(l.by[1])>4*dense).map(({a,b,by,n})=>({what:'moved',by,a,b,parts:n}))
  // Rows that changed places are one change: the order they are in.
  if(shuffled.length>1){const all=k=>{const y0=Math.min(...shuffled.map(l=>l[k][1])),y1=Math.max(...shuffled.map(l=>l[k][1]+l[k][3])),near=lines.filter(l=>l[k][1]+l[k][3]>y0&&l[k][1]<y1),x=Math.min(...near.map(l=>l[k][0]));return[x,y0,Math.max(...near.map(l=>l[k][0]+l[k][2]))-x,y1-y0]};out.push({what:'changed',order:shuffled.length,a:all('a'),b:all('b')})}
  // The same mark on every row of a list went or came as one. So did a picture on every row that is another size now.
  const alike=(T,k)=>{const o=[];for(const t of T){const p=k==='a'?pa:pb,W=k==='a'?wa:wb,g=o.find(g=>Math.abs(g[0].x0-t.x0)<=2&&g[0].w===t.w&&g[0].h===t.h);if(g)g.push(t);else o.push([t])}return o.map(g=>{const x=g[0].x0,y=Math.min(...g.map(t=>t.y0));return{n:g.length,o:g[0],all:g.map(box),at:[x,y,g[0].w,Math.max(...g.map(t=>t.y1))-y+1]}})},ga=alike([...A],'a'),gb=alike([...B],'b')
  for(const g of ga.slice())if(g.n>1){const m=gb.find(m=>m.n===g.n&&Math.abs(m.o.x0-xb-g.o.x0+xa)<=4*dense&&Math.max(m.o.w/g.o.w,g.o.w/m.o.w,m.o.h/g.o.h,g.o.h/m.o.h)<1.5);if(m){ga.splice(ga.indexOf(g),1);gb.splice(gb.indexOf(m),1);out.push({what:'changed',a:g.at,b:m.at,each:g.n,items:[g.all,m.all],sizes:true})}}
  for(const[T,k,what]of[[ga,'a','gone'],[gb,'b','new']])for(const g of T)out.push({what,[k]:g.at,shift:slid(g.o,k),...(g.n>1?{parts:g.n,each:g.n,items:k==='a'?[g.all,[]]:[[],g.all]}:{})});return out}
 // Where some rows do line up, whichever way of telling it is a good deal shorter.
 let redone=false;const lost=one.kept<.1&&!(out.length&&out.every(c=>/recoloured|moved/.test(c.what)));if(!soft&&!lost&&!slide&&one.kept<.6&&out.length>5){const other=rearranged();if(other&&other.length*1.5<out.length){out=other;rooms.length=0;redone=true;how='thing by thing'}}
 if(!soft&&lost){if(slide&&wa===wb&&opt.slide===undefined)return read(A,B,{...opt,slide:0});const other=rearranged();if(other){out=other;rooms.length=0;redone=true;how='thing by thing'}}
 const inside=(a,b)=>a&&b&&a[0]>=b[0]-1&&a[1]>=b[1]-1&&a[0]+a[2]<=b[0]+b[2]+1&&a[1]+a[3]<=b[1]+b[3]+1
 // A line that went and a line that came in the same spot are one line with other words on it.
 if(!soft)for(const g of out.filter(c=>c.what==='gone'&&!(c.parts>1)&&c.a[3]<=60*dense)){const n=out.find(c=>c.what==='new'&&!(c.parts>1)&&[0,c.shift||0,g.shift||0].some(d=>{const X=Math.min(g.a[0]-xa+g.a[2],c.b[0]-xb+c.b[2])-Math.max(g.a[0]-xa,c.b[0]-xb),Y=Math.min(g.a[1]+d+g.a[3],c.b[1]+c.b[3])-Math.max(g.a[1]+d,c.b[1]);return X>Math.min(g.a[2],c.b[2])*.6&&Y>Math.min(g.a[3],c.b[3])*.6})&&Math.max(g.a[3],c.b[3])<Math.min(g.a[3],c.b[3])*1.6&&!((redone||Math.min(g.a[2],c.b[2])<=4*dense)&&Math.max(g.a[2],c.b[2])>Math.min(g.a[2],c.b[2])*4));if(!n)continue;out.splice(out.indexOf(g),1);out.splice(out.indexOf(n),1,{what:'changed',a:g.a,b:n.b})}
 // Space that is only taken from one side of a word and given to the other is how the letters were drawn.
 for(const c of out.filter(c=>c.what==='more space'&&c.by<=4*dense)){const d=out.find(d=>d.what==='less space'&&d.by===c.by&&Math.abs(d.b[1]-c.b[1])<60*dense);if(d&&out.includes(c)){out.splice(out.indexOf(c),1);out.splice(out.indexOf(d),1)}}
 // Where a stretch that changed also grew or shrank, and nothing came or went to explain it, it is the space in it.
 for(const m of rooms){const near=(o,b)=>o[1]+o[3]>b[1]-2&&o[1]<b[1]+b[3]+2;if(out.some(c=>(c.what==='new'&&near(c.b,m.b))||(c.what==='gone'&&near(c.a,m.a))||(/space/.test(c.what)&&near(c.b,m.b))))continue;const text=out.filter(c=>c.what==='changed'&&near(c.b,m.b)&&c.b[3]<=60*dense);if(!text.length)continue;
  // Measured on the next thing down, which has to be the same thing in both: how much further it moved than the words did.
  const under=(T,k)=>{const low=Math.max(...text.map(c=>c[k][1]+c[k][3])),l=Math.min(...text.map(c=>c[k][0])),e=Math.max(...text.map(c=>c[k][0]+c[k][2]));return T.filter(o=>o.y0>=low&&o.x0<e&&o.x1>l).sort((p,q)=>p.y0-q.y0)[0]},p=under(Ta,'a'),q=under(Tb,'b');if(!p||!q||Math.abs(p.w-q.w)>3*dense||Math.abs((p.x0-xa)-(q.x0-xb))>3*dense)continue;const moved=q.y0-p.y0-m.shift;if(Math.abs(moved)<3*dense)continue;const more=moved>0,by=Math.abs(moved),lowB=Math.max(...text.map(c=>c.b[1]+c.b[3]))+4*dense,lowA=Math.max(...text.map(c=>c.a[1]+c.a[3]))+4*dense;out.push({what:more?'more space':'less space',by,a:[m.a[0],lowA,m.a[2],more?0:by],b:[m.b[0],lowB,m.b[2],more?by:0]})}
 // Two names for one change: keep the one that says more.
 out=out.filter((c,i)=>!(c.what==='changed'&&c.a[2]===c.b[2]&&c.a[3]===c.b[3]&&out.some((d,j)=>j!==i&&inside(d.b||d.a,c.b)&&(d.what!=='changed'||(d.b[2]*d.b[3]<c.b[2]*c.b[3])))))
 out=out.filter((c,i)=>!(c.what==='recoloured'&&out.some((d,j)=>j!==i&&d.what==='recoloured'&&inside(c.b,d.b)&&(d.b[2]*d.b[3]>c.b[2]*c.b[3]||d.b[2]*d.b[3]===c.b[2]*c.b[3]&&j<i))))
 out=out.filter(c=>{const o=c.a||c.b,e=c.a?wa:wb;return!((o[2]<=3&&(o[0]<=2||o[0]+o[2]>=e-2))||(o[3]<=3&&o[2]<90&&/changed|new|gone/.test(c.what)))})
 if(slide||opt.crop){const ed=(o,x,W,h)=>o[0]<=x+1||o[0]+o[2]>=x+W0-1||o[1]<=1||o[1]+o[3]>=h-1;out=out.filter(c=>!((c.what==='more space'||c.what==='less space')&&((c.a[1]<=2&&c.b[1]<=2)||(c.a[1]+c.a[3]>=ha-2&&c.b[1]+c.b[3]>=hb-2))&&c.by<60)&&!(!/space/.test(c.what)&&((c.a&&ed(c.a,xa,W0,ha))||(c.b&&ed(c.b,xb,W0,hb)))))}
 // One dot of drift is rounding, not a decision.
 const tiny=out.filter(c=>/space/.test(c.what)&&c.by<=1||c.what==='moved'&&Math.max(...c.by.map(Math.abs))<=1||c.what==='changed'&&c.a[2]===c.b[2]&&c.a[2]>200&&Math.abs(c.a[3]-c.b[3])===1);if(out.length>1)out=out.filter(c=>!tiny.includes(c))
 // The same change said twice, once for each column.
 out=out.filter((c,i)=>!out.some((d,j)=>j<i&&d.what===c.what&&String(d.b)===String(c.b)&&String(d.a)===String(c.a)))
 out.sort((p,q)=>(p.b||p.a)[1]-(q.b||q.a)[1])
 // Room that came with something new is part of it. Room lost at the very bottom is only making up for it.
 out=out.filter(c=>!(/new|gone/.test(c.what)&&c.parts&&(c.b||c.a)[3]<=2))
 for(const[k,sp,side]of[['new','more space','b'],['gone','less space','a']])for(const c of out.filter(c=>c.what===k&&c[side])){const o=c[side],f=out.find(d=>d.what===sp&&(Math.abs(d[side][1]-(o[1]+o[3]))<=24||Math.abs(d[side][1]+d[side][3]-o[1])<=24));if(f){c.room=(c.room||o[3])+f.by;out.splice(out.indexOf(f),1)}}
 {const grew=out.reduce((n,c)=>n+(c.what==='more space'?c.by:c.what==='new'?c.room||0:0),0);out=out.filter(c=>!(c.what==='less space'&&ha===hb&&c.a[1]+c.a[3]>ha*.85&&Math.abs(c.by-grew)<=2))}
 // Nothing below it in either picture: that is only the end of the paper, longer or shorter to make up for the rest.
 if(out.length>1&&ha===hb)out=out.filter(c=>!(/space/.test(c.what)&&!Ta.some(o=>o.y1>c.a[1]+c.a[3]+1)&&!Tb.some(o=>o.y1>c.b[1]+c.b[3]+1)))
 // ---- what to mark, so a screenshot is marked the way HTML is: the words that changed, a whole thing that came or
 // went, and space that was added or taken out.
 const sheet=k=>k==='a'?[pa,wa,ha]:[pb,wb,hb],INK=soft?40:16
 // The colour right round a place, if there is one.
 const round=(p,W,h,[x,y,w,t])=>{const c=new Map();let n=0;const see=(u,v)=>{if(u<0||v<0||u>=W||v>=h)return;const q=p[v*W+u]&0xffffff;c.set(q,(c.get(q)||0)+1);n++};for(let u=x-2;u<x+w+2;u++){see(u,y-2);see(u,y+t+1)}for(let v=y-1;v<y+t+1;v++){see(x-2,v);see(x+w+1,v)}const[q,m]=[...c].sort((i,j)=>j[1]-i[1])[0]||[0,0];return m>n*.7?q:null}
 // How round its corners are: the radius that fits best, and how well it does.
 const corners=(is,w,h)=>{const m=Math.min(w,h)>>1;let best=[1/0,0];for(let r=0;r<=m;r++){let miss=0;for(let y=0;y<m;y++)for(let x=0;x<m;x++){const dx=r-x-.5,dy=r-y-.5,on=dx<=0||dy<=0||dx*dx+dy*dy<=r*r;for(const[u,v]of[[x,y],[w-1-x,y],[x,h-1-y],[w-1-x,h-1-y]])miss+=on!==is(u,v)}if(miss<best[0])best=[miss,r]}return{r:best[1],off:best[0]/(4*m*m||1)}}
 // A thing is more than its ink: the round button an X sits in, the pill round a word. Fill outwards from the ink with
 // the colour it is on, and if that ends soon, and holds little else, that is the thing.
 const holder=(k,o)=>{const[p,W,h]=sheet(k),[x,y,w,t]=o,c=round(p,W,h,o);if(c===null||t>60*dense)return null;const L=Math.max(0,x-420*dense),R=Math.min(W,x+w+420*dense),T=Math.max(0,y-40*dense),B=Math.min(h,y+t+40*dense),V=R-L,on=new Uint8Array(V*(B-T)),st=[];let x0=W,y0=h,x1=0,y1=0;
  for(let u=x-2;u<x+w+2;u++)for(const v of[y-2,y+t+1])if(u>=L&&u<R&&v>=T&&v<B&&near(p[v*W+u],c,4))st.push(v*W+u)
  while(st.length){const q=st.pop(),u=q%W,v=q/W|0,i=(v-T)*V+u-L;if(on[i])continue;on[i]=1;if(u<=L||u>=R-1||v<=T||v>=B-1)return null;if(u<x0)x0=u;if(u>x1)x1=u;if(v<y0)y0=v;if(v>y1)y1=v;for(const n of[q-1,q+1,q-W,q+W])if(near(p[n],c,4))st.push(n)}
  if(!(x0<=x&&y0<=y&&x1>=x+w-1&&y1>=y+t-1))return null;const box=[x0,y0,x1-x0+1,y1-y0+1];if((k==='a'?Ta:Tb).filter(e=>e.x0>=x0&&e.x1<=x1&&e.y0>=y0&&e.y1<=y1&&!(e.x0>=x-1&&e.x1<=x+w&&e.y0>=y-1&&e.y1<=y+t)).length>2)return null
  const fit=corners((u,v)=>!!on[(y0+v-T)*V+x0+u-L],box[2],box[3]);return fit.off<.12?{box,r:fit.r}:null}
 // Or it is filled itself, right to its edges.
 const filled=(k,o)=>{const[p,W,h]=sheet(k),c=round(p,W,h,o);let[x,y,w,t]=o;if(c===null)return null;const none=(l,m,a,b)=>{for(let v=m;v<m+b;v++)for(let u=l;u<l+a;u++)if(!near(p[v*W+u],c,6))return false;return true};while(t>8&&none(x,y,w,1)){y++;t--}while(t>8&&none(x,y+t-1,w,1))t--;while(w>8&&none(x,y,1,t)){x++;w--}while(w>8&&none(x+w-1,y,1,t))w--;if(w<8||t<8)return null;const fit=corners((u,v)=>!near(p[(y+v)*W+x+u],c,6),w,t);return fit.off<.06?{box:[x,y,w,t],r:fit.r}:null}
 const sameSize=(p,q)=>Math.abs(p[2]-q[2])<=2&&Math.abs(p[3]-q[3])<=2,sameSpot=(p,q,dx,dy)=>sameSize(p,q)&&Math.abs(q[0]-p[0]-dx)<=2&&Math.abs(q[1]-p[1]-dy)<=2
 // Lines of a patch, and the words on each: runs of ink with a gap wider than there is between letters.
 const words=(k,[x,y,w,t])=>{const[p,W,H]=sheet(k),bg=parseInt(paint(p,W,{x0:x,y0:y,x1:x+w-1,y1:y+t-1}).bg.replace(/#(..)(..)(..)/,'$3$2$1'),16),ink=(u,v)=>!near(p[v*W+u],bg,INK),out=[];let s=-1,gap=0
  for(let v=y;v<=y+t;v++){let any=false;if(v<y+t)for(let u=x;u<x+w&&!any;u++)any=ink(u,v);if(any){if(s<0)s=v;gap=0}else if(s>=0&&(++gap>2*dense||v===y+t)){const e=v-gap+1,line=[];let a=-1,g=0;const wide=Math.max(3,(e-s)*.2);for(let u=x;u<=x+w;u++){let on=false;if(u<x+w)for(let q=s;q<e&&!on;q++)on=ink(u,q);if(on){if(a<0)a=u;g=0}else if(a>=0&&(++g>=wide||u===x+w)){line.push([a,s,u-g+1-a,e-s]);a=-1}}out.push(line);s=-1}}
  
  // A button is not a word: what the lettering is on has to be what is round it too.
  const on=round(p,W,H,[x,y,w,t]);return{lines:on!==null&&!near(on,bg,soft?40:12)?[]:out,ink}}
 const written=l=>l.length&&l.every(one=>one.length&&one[0][3]<=44*dense)&&l.flat().length<=60
 const reworded=c=>{const A=words('a',c.a),B=words('b',c.b);if(!written(A.lines)||!written(B.lines))return null;const u=A.lines.flat(),v=B.lines.flat(),alike=(m,n)=>{if(Math.abs(m[2]-n[2])>1||Math.abs(m[3]-n[3])>6)return false;for(const d of[0,1,-1]){let g=0,t=0;for(let y=0;y<Math.min(m[3],n[3]);y++)for(let x=1;x<Math.min(m[2],n[2])-1;x++){const i=A.ink(m[0]+x,m[1]+y),j=B.ink(n[0]+x+d,n[1]+y);if(i||j){t++;g+=i===j}}if(t&&g/t>.8)return true}return false}
  const n=u.length,m=v.length,D=Array.from({length:n+1},()=>new Uint16Array(m+1)),E=u.map(i=>v.map(j=>alike(i,j)));for(let i=n-1;i>=0;i--)for(let j=m-1;j>=0;j--)D[i][j]=E[i][j]?D[i+1][j+1]+1:Math.max(D[i+1][j],D[i][j+1]);const went=new Set(u),came=new Set(v);let i=0,j=0;while(i<n&&j<m)if(E[i][j]){went.delete(u[i++]);came.delete(v[j++])}else D[i+1][j]>=D[i][j+1]?i++:j++
  // Hardly any of it stayed: it is a new sentence, not a few new words.
  const all=D[0][0]/Math.max(n,m)<.3,runs=(lines,set)=>lines.flatMap(line=>{const o=[];let r=null;for(const w of line){if(all||set.has(w)){if(r)r[2]=w[0]+w[2]-r[0];else o.push(r=[...w])}else r=null}return o});return{before:runs(A.lines,went),after:runs(B.lines,came)}}
 // Space is what is between two things, so it ends where the next one starts, and is as wide as they are.
 const band=(k,o,n)=>{const[p,W,h]=sheet(k),[x,y,w]=o,plain=v=>{for(let u=x+1;u<x+w;u++)if(!near(p[v*W+u],p[y*W+u],soft?INK:5))return false;return true};let low=y;while(low<h&&plain(low)&&low<y+n+300*dense)low++;if(low<=y)low=y+n;const up=low-n;let l=W,r=0;for(const[s,e]of[[low,Math.min(h,low+30*dense)],[Math.max(0,up-30*dense),up]])if(r<=l)for(let v=s;v<e;v++)for(let u=x+1;u<x+w;u++)if(!near(p[v*W+u],p[v*W+u-1],INK)){if(u<l)l=u;if(u>r)r=u}return r>l?[l,low-n,r-l+1,n]:[x,low-n,w,n]}
 const mark=(as,[left,top,width,height],more={})=>({as,left,top,width,height,...more}),thing=(k,o,h)=>h?mark('thing',h.box,{round:h.r}):mark('thing',o)
 // Is there nothing there now? Then what was there can be put back, faded, to show what went.
 const bare=(k,[x,y,w,t])=>{const[p,W,h]=sheet(k);if(x<0||y<0||x+w>W||y+t>h)return false;const c=p[y*W+x];let bad=0;for(let v=y;v<y+t;v++)for(let u=x;u<x+w;u++)bad+=!near(p[v*W+u],c,soft?24:8);return bad<=w*t*.004}
 // A faint button can come apart into bits of rim and what is in it. Bits that touch, and make one filled shape, are one.
 if(!soft)for(const c of out.slice()){if(!out.includes(c)||!/new|gone/.test(c.what)||c.parts>1)continue;const k=c.a?'a':'b',g=8*dense,bits=[c];let u=c[k],more=true;while(more){more=false;for(const d of out)if(!bits.includes(d)&&d.what===c.what&&!(d.parts>1)){const q=d[k];if(u[0]>q[0]+q[2]+g||q[0]>u[0]+u[2]+g||u[1]>q[1]+q[3]+g||q[1]>u[1]+u[3]+g)continue;const x=Math.min(u[0],q[0]),y=Math.min(u[1],q[1]);u=[x,y,Math.max(u[0]+u[2],q[0]+q[2])-x,Math.max(u[1]+u[3],q[1]+q[3])-y];bits.push(d);more=true}}const one=bits.length>1&&filled(k,u);if(one){c[k]=one.box;out=out.filter(d=>d===c||!bits.includes(d))}}
 // One went and one just like it came, at the same edge: that is one thing in a new colour, not two things.
 const close=(p,q)=>p&&q&&Math.abs(p[0]-q[0])<=3&&Math.abs(p[1]-q[1])<=3&&Math.abs(p[2]-q[2])<=4&&Math.abs(p[3]-q[3])<=4
 if(!soft){for(const c of out)if((c.what==='gone'||c.what==='new')&&!(c.parts>1)){const k=c.a?'a':'b';c.full=(filled(k,c[k])||{}).box||c[k]}
  for(const g of out.filter(c=>c.what==='gone'&&c.full)){if(g.done)continue;const n=out.find(c=>c.what==='new'&&!c.done&&c.full&&Math.abs(c.b[0]-xb-(g.a[0]-xa))<=2&&sameSize(g.a,c.b)&&Math.abs(c.b[1]-g.a[1])<=140*dense);if(!n)continue;const big=(p,W,o)=>{const m=new Map();for(let y=o[1]+4;y<o[1]+o[3]-4;y+=2)for(let x=o[0]+4;x<o[0]+o[2]-4;x+=2){const v=p[y*W+x]&0xffffff;m.set(v,(m.get(v)||0)+1)}return hex([...m].sort((i,j)=>j[1]-i[1])[0][0])},u=big(pa,wa,g.a),v=big(pb,wb,n.b);if(u===v)continue;g.done=n.done=1;for(const c of out)if(c!==g&&c!==n&&((c.what==='gone'&&inside(c.a,g.a))||(c.what==='new'&&inside(c.b,n.b))))c.done=1;out.push({what:'recoloured',a:g.a,b:n.b,behind:[u,v]})}
  out=out.filter(c=>!c.done)}
 // A card that is only taller because of what came into it is not a change of its own.
 out=out.filter(c=>!(c.what==='changed'&&Math.abs(c.a[2]-c.b[2])<=3*dense&&Math.abs(c.b[3]-c.a[3])>6*dense&&(()=>{let n=0;for(const d of out)if(d!==c){// Faint, only its two sides may show, each a sliver of its own.
   const has=(o,b)=>inside(o,b)||(b[2]<=16*dense&&o[1]>=b[1]-2&&o[1]+o[3]<=b[1]+b[3]+2);if(d.what==='new'&&has(d.b,c.b))n+=d.room||d.b[3];if(d.what==='gone'&&has(d.a,c.a))n-=d.room||d.a[3]}return n&&Math.abs(n-(c.b[3]-c.a[3]))<=8*dense})()))
 // Is it lettering? Thin strokes with ground between them, not a switch or a picture.
 const letters=(k,o)=>{const w=words(k,o);return written(w.lines)&&w.lines.flat().every(([x,y,a,b])=>{let n=0;for(let v=y;v<y+b;v++)for(let u=x;u<x+a;u++)n+=w.ink(u,v);return b<=5*dense||a<b*1.3||n<a*b*.66})?w.lines:null}
 const runOf=line=>{const y=Math.min(...line.map(o=>o[1]));return[line[0][0],y,line.at(-1)[0]+line.at(-1)[2]-line[0][0],Math.max(...line.map(o=>o[1]+o[3]))-y]}
 for(const c of out){c.marks={before:[],after:[]};const{before,after}=c.marks,say=n=>[xb-xa,n]
  if(c.order)continue;if(c.items){const real=(k,o)=>(filled(k,o)||{box:o}).box;if(c.sizes)c.sizes=[real('a',c.items[0][0]),real('b',c.items[1][0])].map(o=>o.slice(2));for(const[side,k,all]of[[before,'a',c.items[0]],[after,'b',c.items[1]]])if(!c.sizes)side.push(...all.map(o=>thing(k,o,filled(k,o))));continue}
  if(/space/.test(c.what)){const more=c.what==='more space';(more?after:before).push(mark('space',band(more?'b':'a',more?c.b:c.a,c.by),{says:(more?'+':'−')+c.by/scale}));continue}
  if(c.what==='new'||c.what==='gone'){const k=c.what==='new'?'b':'a',o=c[k],[dx,dy]=say(c.shift||0),other=k==='b'?'a':'b',there=[o[0]+(k==='b'?-dx:dx),o[1]+(k==='b'?-dy:dy),o[2],o[3]];let h=soft||c.parts>1?null:holder(k,o)
   // What it sits in was there all along: only what is in it is new.
   if(h){const spot=[h.box[0]+there[0]-o[0],h.box[1]+there[1]-o[1],h.box[2],h.box[3]],[p,W,H]=sheet(other),at=round(p,W,H,[spot[0]+3,spot[1]+3,spot[2]-6,spot[3]-6]),out=round(p,W,H,spot);if(at!==null&&out!==null&&!near(at,out,4))h=null}
   h=h||(soft?null:filled(k,o));if(h)c[k]=h.box;
   const own=k==='b'?after:before,[y0,y1]=[c[k][1],c[k][1]+c[k][3]],held=c.parts>1?(k==='a'?Ta:Tb).filter(e=>e.y0>=y0-1&&e.y1<=y1&&e.x0>=c[k][0]-1&&e.x1<=c[k][0]+c[k][2]&&e.h>3*dense).map(box):[c[k]],inked=h?[]:held.map(e=>letters(k,e))
   if(held.length&&c.parts>1){const x=Math.min(...held.map(e=>e[0])),y=Math.min(...held.map(e=>e[1]));c[k]=[x,y,Math.max(...held.map(e=>e[0]+e[2]))-x,Math.max(...held.map(e=>e[1]+e[3]))-y]}
   if(!soft&&inked.length&&inked.every(Boolean))own.push(...inked.flat().map(line=>mark('words',runOf(line))));else own.push(thing(k,c[k],h))
   if(k==='a'){const now=[c.a[0]+dx,c.a[1]+dy,c.a[2],c.a[3]];if(c.a[3]<=160*dense&&bare('b',now))after.push(mark('was',now,{from:[c.a[0],c.a[1]],...(h?{round:h.r}:{})}));else if(redone)c.lost=true}continue}
  if(!soft&&(c.what==='moved'||c.behind)){const p=holder('a',c.a)||filled('a',c.a),q=holder('b',c.b)||filled('b',c.b);if(p&&q&&sameSpot(p.box,q.box,c.b[0]-c.a[0],c.b[1]-c.a[1])){c.a=p.box;c.b=q.box;c.round=q.r}}
  if(c.what==='changed'){const w=reworded(c);if(w&&w.before.length+w.after.length){c.worded=true;before.push(...w.before.map(o=>mark('words',o)));after.push(...w.after.map(o=>mark('words',o)))}}}
 // On a redesign the bits of a faint button are not on lines of their own, so what is left of them goes with it.
 if(redone){const most=(o,b)=>Math.max(0,Math.min(o[0]+o[2],b[0]+b[2]+8*dense)-Math.max(o[0],b[0]-8*dense))*Math.max(0,Math.min(o[1]+o[3],b[1]+b[3]+4*dense)-Math.max(o[1],b[1]-4*dense))>o[2]*o[3]*.6;out=out.filter(c=>!(/new|gone/.test(c.what)&&!c.each&&out.some(d=>d!==c&&d.what===c.what&&!d.each&&(d.a||d.b)[2]*(d.a||d.b)[3]>(c.a||c.b)[2]*(c.a||c.b)[3]&&most(c.a||c.b,d.a||d.b))))}
 // A thing and its own outline are one.
 out=out.filter((c,i)=>!out.some((d,j)=>j<i&&d.what===c.what&&/new|gone/.test(c.what)&&close(d.a||d.b,c.a||c.b)))
 out.sort((p,q)=>(p.b||p.a)[1]-(q.b||q.a)[1])
 // A button that is only wider because of the words on it is told by its words.
 out=out.filter(c=>!(c.what==='changed'&&!c.worded&&out.some(d=>d!==c&&d.worded&&inside(d.a,c.a)&&inside(d.b,c.b)&&d.b[3]>c.b[3]*.25&&Math.abs(c.a[3]-c.b[3])<=2*dense)))
 // Lines of one sentence are one change.
 for(let i=0;i<out.length;i++)for(let j=i+1;j<out.length;j++){const c=out[i],d=out[j];const line=e=>e.worded||(/new|gone/.test(e.what)&&[...e.marks.before,...e.marks.after].every(m=>m.as==='words'));if(!line(c)||!line(d)||!(c.worded||d.worded))continue;const next=k=>!c[k]||!d[k]||(Math.abs(c[k][0]-d[k][0])<=4*dense&&d[k][1]-c[k][1]-c[k][3]<Math.min(c[k][3],d[k][3],24*dense)*1.1&&d[k][1]>=c[k][1]+c[k][3]-2);if(!(c.a&&d.a)&&!(c.b&&d.b)||!next('a')||!next('b'))continue;const u=k=>{if(!c[k]||!d[k])return c[k]||d[k];const x=Math.min(c[k][0],d[k][0]),y=c[k][1];return[x,y,Math.max(c[k][0]+c[k][2],d[k][0]+d[k][2])-x,d[k][1]+d[k][3]-y]};c.a=u('a');c.b=u('b');c.worded=true;c.what='changed';c.marks.before.push(...d.marks.before);c.marks.after.push(...d.marks.after);out.splice(j--,1)}
 // Words on one line share one height, whichever letters hang below it.
 for(const c of out)for(const side of['before','after'])for(const m of c.marks[side])if(m.as==='words')for(const n of c.marks[side])if(n.as==='words'&&n!==m&&Math.abs(n.top-m.top)<=3*dense){const y=Math.min(m.top,n.top),e=Math.max(m.top+m.height,n.top+n.height);m.top=n.top=y;m.height=n.height=e-y}
 // The two sides of a faint card, each a sliver, are not things of their own.
 {const side=(c,k)=>{const o=c[k];return o&&o[2]<=4*dense&&o[3]>=5*o[2]&&(k==='a'?Ta:Tb).some(t=>Math.abs(t.x0-o[0])>30*dense&&Math.abs(t.w-o[2])<=2&&Math.abs(t.h-o[3])<=4*dense&&Math.abs(t.y0-o[1])<=4*dense)};out=out.filter(c=>!(c.what==='new'&&side(c,'b')||c.what==='gone'&&side(c,'a')))}
 // One change told twice, for a button and for the words on it, or for the words on what went and on what came.
 {const room=(o,n)=>[o[0]-n,o[1]-n,o[2]+n*2,o[3]+n*2];out=out.filter((c,i)=>!(c.worded&&out.some((d,j)=>j!==i&&d.worded&&inside(c.a,room(d.a,4*dense))&&inside(c.b,room(d.b,4*dense))&&(d.a[2]*d.a[3]>c.a[2]*c.a[3]||j<i&&d.a[2]*d.a[3]===c.a[2]*c.a[3]))));
  out=out.filter(c=>!(c.worded&&out.some(d=>d.what==='gone'&&inside(c.a,room(d.a,2)))&&out.some(d=>d.what==='new'&&inside(c.b,room(d.b,2)))))}
 // The same words a little along the same line, such as a tab that made room for another, only followed from it.
 const alike=(a,b)=>{const w=Math.min(a[2],b[2]),h=Math.min(a[3],b[3]);let best=0;for(let dx=-2;dx<3;dx++)for(let dy=-1;dy<2;dy++){let n=0,bad=0;const p0=pa[a[1]*wa+a[0]],q0=pb[b[1]*wb+b[0]];for(let y=0;y<h;y++)for(let x=0;x<w;x++){const p=pa[(a[1]+y)*wa+a[0]+x],q=pb[(b[1]+dy+y)*wb+b[0]+dx+x];if(near(p,p0,60)&&near(q,q0,60))continue;n++;bad+=!near(p,q,90)}if(n)best=Math.max(best,1-bad/n)}return best}
 let slid=0;if(!soft)for(const g of out.filter(c=>c.what==='gone'&&!c.each)){const n=out.find(c=>c.what==='new'&&!c.each&&Math.abs(c.b[1]-g.a[1])<=3*dense&&Math.abs(c.b[2]-g.a[2])<=2*dense&&Math.abs(c.b[3]-g.a[3])<=2*dense&&alike(g.a,c.b)>.72);if(n){out=out.filter(c=>c!==g&&c!==n);slid++}}
 const kept=one.kept
 return{scale,dense,size:[[wa,ha],[wb,hb]],slide,soft,how,kept,redone,slid,changes:out}}
// From what was measured to the list the page takes.
function list(r, A, B) {
 const own = (n) => Math.round(n / r.scale * 10) / 10, px = (n) => Math.abs(own(n)) + " px", place = ([left, top, width, height]) => ({ left, top, width: Math.max(1, width), height: Math.max(1, height) }), clip = ([x, y, w, h], I) => { const l = Math.max(0, Math.round(x)), t = Math.max(0, Math.round(y)); return [l, t, Math.min(I.width - l, Math.round(w)), Math.min(I.height - t, Math.round(h))]; };
const marked = (c) => ({ ...(c.round ? { round: c.round } : {}), marks: c.marks });
 return r.changes.map((c) => ({ ...told(c), ...marked(c) }));
 function told(c) {
  const a = c.a, b = c.b, one = { name: "" };
  if (/space/.test(c.what)) { const more = c.what === "more space", mark = more ? c.marks.after[0] : c.marks.before[0], [x, w, low] = [mark.left, mark.width, mark.top + mark.height], other = more ? low - c.by - (b[1] - a[1]) : low + (b[1] - a[1]), pad = 8 * r.dense, slide = more ? -r.slide : r.slide, here = [x, mark.top, w, mark.height], there = [x + slide, more ? mark.top - (b[1] - a[1]) - pad : mark.top + (b[1] - a[1]) - pad, w, pad * 2]; return { ...one, hint: px(c.by) + (more ? " of space added" : " of space taken out"), kind: "changed", whereBefore: place(clip(more ? there : here, A)), whereAfter: place(clip(more ? here : there, B)), measurements: { Space: px(c.by) + (more ? " more" : " less") } }; }
  if (c.what === "moved") { const [x, y] = c.by, say = [x && px(x) + (x > 0 ? " right" : " left"), y && px(y) + (y > 0 ? " down" : " up")].filter(Boolean).join(", "); return { ...one, hint: "moved " + say, kind: "moved", whereBefore: place(a), whereAfter: place(b), measurements: { Moved: say } }; }
  const each = c.each ? c.each + " alike, " : "";
  if (c.order) return { ...one, hint: "the same rows in another order", kind: "changed", whereBefore: place(a), whereAfter: place(b) };
  if (c.sizes) return { ...one, hint: each + "another size", kind: "changed", whereBefore: place(a), whereAfter: place(b), measurements: { Size: { from: c.sizes[0].map(own).join(" by ") + " px", to: c.sizes[1].map(own).join(" by ") + " px" } } };
  if (c.what === "new") return { ...one, hint: each + "new, " + own(b[2]) + " by " + own(b[3]) + " px" + (c.under && c.room > b[3] + 3 ? ", and what is under it moved down " + px(c.room) : ""), ...(c.shift ? { kind: "new", whereBefore: place(clip([b[0] - r.slide, b[1] - c.shift, b[2], b[3]], A)) } : {}), whereAfter: place(b) };
  if (c.what === "gone") return { ...one, hint: each + "gone, it was " + own(a[2]) + " by " + own(a[3]) + " px", kind: "gone", whereBefore: place(a), ...(c.lost ? {} : { whereAfter: place(clip([a[0] + r.slide, a[1] + c.shift, a[2], a[3]], B)) }) };
  if (c.what === "recoloured") return { ...one, hint: c.colour ? "new colour" : "new background", kind: "changed", whereBefore: place(a), whereAfter: place(b), measurements: { ...(c.colour ? { Colour: { from: c.colour[0], to: c.colour[1] } } : {}), ...(c.behind ? { Background: { from: c.behind[0], to: c.behind[1] } } : {}) } };
  const grew = c.worded ? [0, 0] : [b[2] - a[2], b[3] - a[3]], sizes = {}; if (Math.abs(grew[0]) > 3) sizes.Width = { from: own(a[2]) + " px", to: own(b[2]) + " px" }; if (Math.abs(grew[1]) > 3) sizes.Height = { from: own(a[3]) + " px", to: own(b[3]) + " px" };
  return { ...one, hint: c.worded ? "other words" : "looks different: other words, or drawn another way", kind: "changed", whereBefore: place(a), whereAfter: place(b), ...(Object.keys(sizes).length ? { measurements: sizes } : {}) };
 }
}
const open = (id) => new Promise((done, stop) => { const image = document.getElementById(id), go = () => { const canvas = document.createElement("canvas"); canvas.width = image.naturalWidth; canvas.height = image.naturalHeight; const x = canvas.getContext("2d"); x.fillStyle = "#fff"; x.fillRect(0, 0, canvas.width, canvas.height); x.drawImage(image, 0, 0); done(x.getImageData(0, 0, canvas.width, canvas.height)); }; if (image.complete && image.naturalWidth) go(); else { image.onload = go; image.onerror = () => stop(Error("The " + id + " picture could not be opened.")); } });
const write = (state, data) => { document.getElementById("diff-anything-result").textContent = JSON.stringify(data, null, 2).replace(/<\//g, "<\\/"); document.documentElement.dataset.diffAnythingPage = "1x1"; document.documentElement.dataset.diffAnything = state; };
addEventListener("load", async () => {
 try {
  const A = await open("before"), B = await open("after"); if (A.width * A.height > 4e7 || Math.max(A.height, B.height) > 12000) throw Error("The pictures are too big: crop both to the part that changed.");
  // A Mac writes into a screenshot how many dots it has to the inch. 144 is a screen with two dots for each pixel.
  const perInch = (id) => { const src = document.getElementById(id).src; if (!/^data:image.png/.test(src)) return 0; const bytes = atob(src.slice(src.indexOf(",") + 1, src.indexOf(",") + 5333)), at = bytes.indexOf("pHYs"); if (at < 0 || bytes.charCodeAt(at + 12) !== 1) return 0; let n = 0; for (let k = 4; k < 8; k++) n = n * 256 + bytes.charCodeAt(at + k); return n * 0.0254; }, told = Number(document.documentElement.dataset.scale) || 0, written = Math.round(Math.min(perInch("before"), perInch("after")) / 72), scale = told || (written >= 2 && written <= 4 ? written : 1);
  const r = read(A, B, { scale }); if (r.kept < 0.1 && !r.redone && !(r.changes.length && r.changes.every((c) => /recoloured|moved/.test(c.what)))) throw Error("These look like two different things, not two versions of one: almost nothing on them lines up. Show them side by side, or crop both to the part they share.");
  const found = list(r, A, B), warnings = [];
  if (r.soft) warnings.push("At least one looks like a squashed copy, such as a JPEG from a chat app. Some of these may be noise and some changes may be missed. Use the original files if there are any.");
  if (scale === 1 && !told && r.dense > 1) warnings.push("The lettering is large, so these may be from a screen with two dots for every pixel. If they are, run it again with --scale 2, or every size here is twice what it should be.");
  if (r.slide) warnings.push("The two are cropped differently: " + Math.abs(r.slide) + " px sideways. Anything cut off by it is left out.");
  if (r.redone) warnings.push("This is a redesign: hardly anything is where it was, so things were matched wherever they are now. Look at both pictures for one thing that went in one place and came back in another, such as a search box that is a tab now, and tell it as one change.");
  if (r.slid) warnings.push(r.slid + (r.slid === 1 ? " thing" : " things") + " only slid along the line it is on, to make room for another. Left out.");
  if (found.length > 12) warnings.push(found.length + " changes is a lot to show. Keep the ones that matter, or crop to one part.");
  write("ready", { measuredBy: "Diff Anything, from the pictures", ...(warnings.length ? { warnings } : {}), changes: found });
 } catch (error) { write("failed", { error: error.message }); }
});
})();
