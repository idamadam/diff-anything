// Finds what changed between two pictures of the same thing, such as two screenshots, and writes it as a list for
// <diff-version changes="...">. Run by scripts/read-pictures.sh in the browser the skill already uses.
//
// It sees dots, not things. So it lines the rows of the two pictures up the way a text diff lines up lines, finds the
// things on them as patches of dots that differ from their neighbours, and measures. It leaves every name empty, with a
// hint: naming takes somebody who can look.
(function () {
function read(A,B,opt={}){opt={row:9,...opt};
 const P=I=>new Uint32Array(I.data.buffer),pa=P(A),pb=P(B),wa=A.width,wb=B.width,ha=A.height,hb=B.height,w=Math.min(wa,wb),X0=opt.x0||0
 const near=(p,q,t=14)=>Math.abs((p&255)-(q&255))<=t&&Math.abs((p>>8&255)-(q>>8&255))<=t&&Math.abs((p>>16&255)-(q>>16&255))<=t
 const hash=(p,W,h,x)=>{const o=new Uint32Array(h);for(let y=0;y<h;y++){let v=2166136261;for(let i=0,k=y*W+x;i<w;i++,k++)v=Math.imul(v^(p[k]&0xf8f8f8),16777619);o[y]=v}return o}
 // Different widths, or cropped differently: slide sideways to where the busy columns agree.
 const cols=(p,W,h)=>{const o=new Float32Array(W);for(let y=0;y<h;y+=2)for(let x=1;x<W;x++)if(!near(p[y*W+x],p[y*W+x-1],30))o[x]++;return o},ga=cols(pa,wa,ha),gb=cols(pb,wb,hb),R=wa===wb?24:Math.abs(wa-wb)+24
 let slide=0,low=1/0;for(let d=-R;d<=R;d++){let e=0,n=0;for(let x=Math.max(0,-d);x<wa&&x+d<wb;x++){e+=Math.abs(ga[x]-gb[x+d]);n++}e=n>w*.6?e/n+Math.abs(d)*1e-4:1/0;if(e<low){low=e;slide=d}}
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
 function things(p,W,h){const M=new Uint8Array(W*h);for(let y=0;y<h;y++)for(let x=0;x<W;x++){const k=y*W+x;if(x+1<W&&!near(p[k],p[k+1],TOL)){M[k]=M[k+1]=1}if(y+1<h&&!near(p[k],p[k+W],TOL)){M[k]=M[k+W]=1}}
  const J=M.slice();for(let y=0;y<h;y++){let l=-99;for(let x=0;x<W;x++)if(M[y*W+x]){if(x-l>1&&x-l<=9)J.fill(1,y*W+l,y*W+x);l=x}}for(let x=0;x<W;x++){let l=-99;for(let y=0;y<h;y++)if(M[y*W+x]){if(y-l>1&&y-l<=3)for(let t=l;t<y;t++)J[t*W+x]=1;l=y}}
  const id=new Int32Array(W*h),out=[],st=[];for(let s=0;s<J.length;s++){if(!J[s]||id[s])continue;const o={x0:W,y0:h,x1:0,y1:0,ink:0,id:out.length+1};id[s]=o.id;st.push(s);while(st.length){const k=st.pop(),x=k%W,y=k/W|0;if(M[k]){o.ink++;if(x<o.x0)o.x0=x;if(x>o.x1)o.x1=x;if(y<o.y0)o.y0=y;if(y>o.y1)o.y1=y}for(let dy=-1;dy<2;dy++)for(let dx=-1;dx<2;dx++){const X=x+dx,Y=y+dy,q=Y*W+X;if(X>=0&&Y>=0&&X<W&&Y<h&&J[q]&&!id[q]){id[q]=o.id;st.push(q)}}}o.w=o.x1-o.x0+1;o.h=o.y1-o.y0+1;out.push(o)}
  return out.filter(o=>o.ink>6)}
 const Ta=things(pa,wa,ha),Tb=things(pb,wb,hb),hex=v=>'#'+[v&255,v>>8&255,v>>16&255].map(x=>x.toString(16).padStart(2,'0')).join('')
 const lum=(p,k)=>((p[k]&255)+2*(p[k]>>8&255)+(p[k]>>16&255))/4,avg=(p,W,x,y)=>{let s=0;for(let j=-1;j<2;j++)for(let i=-1;i<2;i++)s+=lum(p,Math.max(0,Math.min(p.length-1,(y+j)*W+x+i)));return s/9},still=(a,b)=>{const dx=xb-xa,x0=Math.min(a.x0,b.x0-dx),x1=Math.max(a.x1,b.x1-dx),n=Math.max(a.h,b.h);let bad=0,t=0;for(let y=0;y<n;y++)for(let x=x0;x<=x1;x++){if(x<1||x+dx<1||x>=wa-1||x+dx>=wb-1)continue;t++;bad+=Math.abs(avg(pa,wa,x,a.y0+y)-avg(pb,wb,x+dx,b.y0+y))>22}return bad/Math.max(1,t)<.02}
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
   for(const[q,a,b]of rest){if(a.u||b.u||q<.12)continue;a.u=b.u=1;const u=paint(pa,wa,a),v=paint(pb,wb,b),c={what:'changed',a:box(a),b:box(b)};const far=(p,q)=>[1,3,5].some(i=>Math.abs(parseInt(p.slice(i,i+2),16)-parseInt(q.slice(i,i+2),16))>(soft?26:6));if(shape(a,b)>(soft?.86:a.w===b.w&&a.h===b.h?.8:.93)){c.what='recoloured';if(u.ink&&v.ink&&far(u.ink,v.ink))c.colour=[u.ink,v.ink];if(far(u.bg,v.bg))c.behind=[u.bg,v.bg];if(!c.colour&&!c.behind){if(soft)continue;c.what='changed'}}out.push(c)}
   for(const a of ca)if(!a.u&&a.ink>14)out.push({what:'gone',a:box(a),shift:b0-a0});for(const b of cb)if(!b.u&&b.ink>14)out.push({what:'new',b:box(b),shift:b0-a0});for(const o of[...ca,...cb])delete o.u}
  return out}
 // Things side by side can move on their own, like a menu beside a page. Try the picture whole, then in columns.
 const quiet=[];{const busy=new Uint16Array(W0),span=[ha,hb];for(const[T,x]of[[Ta,xa],[Tb,xb]])for(const o of T)if(!(o.w>W0*.6&&o.h<6))for(let i=Math.max(0,o.x0-x);i<=Math.min(W0-1,o.x1-x);i++)busy[i]++;let s=0;for(let x=0;x<=W0;x++)if(x===W0||busy[x]>2){if(x-s>=14&&s>0&&x<W0)quiet.push((s+x)>>1);s=x+1}}
 const one=lines(0,W0);let out=changes(one),how='whole';if(out.length>1&&quiet.length&&!opt.whole){const e=[0,...quiet,W0],all=[];for(let k=0;k+1<e.length;k++)for(const c of changes(lines(e[k],e[k+1])))if(!all.some(d=>d.what===c.what&&/space/.test(c.what)&&d.by===c.by&&Math.abs(d.b[1]-c.b[1])<24))all.push(c);if(all.length<out.length){out=all;how=e.length-1+' columns'}}
 // Two names for one change: keep the one that says more.
 const inside=(a,b)=>a&&b&&a[0]>=b[0]-1&&a[1]>=b[1]-1&&a[0]+a[2]<=b[0]+b[2]+1&&a[1]+a[3]<=b[1]+b[3]+1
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
 const kept=one.kept
 return{size:[[wa,ha],[wb,hb]],slide,soft,how,kept,changes:out}}
// From what was measured to the list the page takes.
function list(r, A, B) {
 const px = (n) => Math.abs(n) + " px", place = ([left, top, width, height]) => ({ left, top, width: Math.max(1, width), height: Math.max(1, height) }), clip = ([x, y, w, h], I) => { const l = Math.max(0, Math.round(x)), t = Math.max(0, Math.round(y)); return [l, t, Math.min(I.width - l, Math.round(w)), Math.min(I.height - t, Math.round(h))]; };
 // Where there is something to see just above a band of space, so its close-up is not of empty paper.
 const near = (I, x, y, w) => { const p = new Uint32Array(I.data.buffer), W = I.width; let l = W, r = 0; for (let v = Math.max(0, y - 24); v < y; v++) for (let u = Math.max(1, x); u < Math.min(W, x + w); u++) if (p[v * W + u] !== p[v * W + u - 1]) { l = Math.min(l, u); r = Math.max(r, u); } return r > l ? [l, Math.min(r - l + 1, Math.max(160, W * 0.3))] : [x, Math.min(w, Math.max(160, W * 0.3))]; };
 return r.changes.map((c) => {
  const a = c.a, b = c.b, one = { name: "" };
  if (/space/.test(c.what)) { const more = c.what === "more space", pad = 14, [x, w] = near(B, b[0], b[1], b[2]); return { ...one, hint: px(c.by) + (more ? " of space added" : " of space taken out"), kind: "changed", whereBefore: place(clip([x - r.slide, a[1] - pad, w, a[3] + pad * 2], A)), whereAfter: place(clip([x, b[1] - pad, w, b[3] + pad * 2], B)), measurements: { Space: px(c.by) + (more ? " more" : " less") } }; }
  if (c.what === "moved") { const [x, y] = c.by, say = [x && px(x) + (x > 0 ? " right" : " left"), y && px(y) + (y > 0 ? " down" : " up")].filter(Boolean).join(", "); return { ...one, hint: "moved " + say, kind: "moved", whereBefore: place(a), whereAfter: place(b), measurements: { Moved: say } }; }
  if (c.what === "new") return { ...one, hint: "new, " + b[2] + " by " + b[3] + " px" + (c.under && c.room > b[3] + 3 ? ", and what is under it moved down " + px(c.room) : ""), ...(c.shift ? { kind: "new", whereBefore: place(clip([b[0] - r.slide, b[1] - c.shift, b[2], b[3]], A)) } : {}), whereAfter: place(b) };
  if (c.what === "gone") return { ...one, hint: "gone, it was " + a[2] + " by " + a[3] + " px", kind: "gone", whereBefore: place(a), whereAfter: place(clip([a[0] + r.slide, a[1] + c.shift, a[2], a[3]], B)) };
  if (c.what === "recoloured") return { ...one, hint: c.colour ? "new colour" : "new background", kind: "changed", whereBefore: place(a), whereAfter: place(b), measurements: { ...(c.colour ? { Colour: { from: c.colour[0], to: c.colour[1] } } : {}), ...(c.behind ? { Background: { from: c.behind[0], to: c.behind[1] } } : {}) } };
  const grew = [b[2] - a[2], b[3] - a[3]], sizes = {}; if (Math.abs(grew[0]) > 3) sizes.Width = { from: a[2] + " px", to: b[2] + " px" }; if (Math.abs(grew[1]) > 3) sizes.Height = { from: a[3] + " px", to: b[3] + " px" };
  return { ...one, hint: "looks different: other words, or drawn another way", kind: "changed", whereBefore: place(a), whereAfter: place(b), ...(Object.keys(sizes).length ? { measurements: sizes } : {}) };
 });
}
const open = (id) => new Promise((done, stop) => { const image = document.getElementById(id), go = () => { const canvas = document.createElement("canvas"); canvas.width = image.naturalWidth; canvas.height = image.naturalHeight; const x = canvas.getContext("2d"); x.fillStyle = "#fff"; x.fillRect(0, 0, canvas.width, canvas.height); x.drawImage(image, 0, 0); done(x.getImageData(0, 0, canvas.width, canvas.height)); }; if (image.complete && image.naturalWidth) go(); else { image.onload = go; image.onerror = () => stop(Error("The " + id + " picture could not be opened.")); } });
const write = (state, data) => { document.getElementById("diff-anything-result").textContent = JSON.stringify(data, null, 2).replace(/<\//g, "<\\/"); document.documentElement.dataset.diffAnythingPage = "1x1"; document.documentElement.dataset.diffAnything = state; };
addEventListener("load", async () => {
 try {
  const A = await open("before"), B = await open("after"); if (A.width * A.height > 4e7 || Math.max(A.height, B.height) > 12000) throw Error("The pictures are too big: crop both to the part that changed.");
  const r = read(A, B); if (r.kept < 0.1 && !(r.changes.length && r.changes.every((c) => /recoloured|moved/.test(c.what)))) throw Error("These look like two different things, not two versions of one: almost nothing on them lines up. Show them side by side, or crop both to the part they share.");
  const found = list(r, A, B), warnings = [];
  if (r.soft) warnings.push("At least one looks like a squashed copy, such as a JPEG from a chat app. Some of these may be noise and some changes may be missed. Use the original files if there are any.");
  if (r.slide) warnings.push("The two are cropped differently: " + Math.abs(r.slide) + " px sideways. Anything cut off by it is left out.");
  if (found.length > 12) warnings.push(found.length + " changes is a lot to show. Keep the ones that matter, or crop to one part.");
  write("ready", { measuredBy: "Diff Anything, from the pictures", ...(warnings.length ? { warnings } : {}), changes: found });
 } catch (error) { write("failed", { error: error.message }); }
});
})();
