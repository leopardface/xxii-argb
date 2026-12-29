const clamp=(x,max=1)=>Math.min(max,Math.max(0,x));
export const ops=["Pulse","Bass","Treble","Reverse RGB","Invert","Sparkle","Threshold","Tint","RPM","Battery","Screen","Media","Event"];
export const events=["FiveM","Discord","Galaxy Clips","OBS","Spotify","Windows"];
export function timed(l){return l.keys?.length||l.nodes?.length||l.media?.frames?.length>1||l.rpmSync}
export function flags(layers){
 const on=layers.filter(l=>l.on),m=on.map(l=>l.mode),nodes=on.flatMap(l=>l.nodes||[]),has=k=>nodes.some(n=>n.op===k);
 return {audio:m.some(i=>[34,62,74].includes(i))||has("Bass")||has("Treble"),input:m.some(i=>[35,36,67].includes(i)),screen:m.includes(39)||has("Screen"),temp:m.some(i=>[37,38].includes(i))||has("RPM")||on.some(l=>l.rpmSync),battery:has("Battery")};
}
export function keyValue(l,t){
 const k=l.keys;if(!k?.length)return 1;
 const period=Math.max(0.2,+l.period||5),u=(t%period)/period*100;
 let j=k.findIndex(p=>p[0]>u);
 if(j<0)j=k.length;
 const [a,v]=k[j-1]||[k.at(-1)[0]-100,k.at(-1)[1]];
 const [b,w]=k[j]||[k[0][0]+100,k[0][1]];
 let q=clamp((u-a)/Math.max(0.001,b-a));
 if(l.ease==="Hold")q=0;
 if(l.ease==="Smooth")q=q*q*(3-2*q);
 return (v+(w-v)*q)/100;
}
export function prepare(l,s,t,m){
 const g=l.folder?s.folders?.[l.folder]:null;
 const frame=l.media?.frames;
 return {on:l.on&&g?.on!==false,alpha:l.alpha*keyValue(l,t)*(g?.opacity??100)/100,brightness:l.brightness*(g?.brightness??100)/100,
 bitmap:frame?.[Math.floor(t*(l.media.fps||1))%frame.length],rate:l.rpmSync&&m.temp?.rpm?clamp(m.temp.rpm/1200,5):1};
}
const cell=(p,w,h)=>Math.floor(clamp(p.y,0.99999)*h)*w+Math.floor(clamp(p.x,0.99999)*w);
export function processPixel(l,p,c,t,m){
 if(l.bitmap){
 const i=cell(p,24,16)*6;let n=parseInt(l.bitmap.slice(i,i+6),16)||0;
 c=[n>>>16,n>>>8&255,n&255].map(x=>x*l.brightness/100)
 }
 for(const node of l.nodes||[]){
 const w=clamp(node.amount/100),f=(v)=>c.map(n=>n*v);
 let v=c;
 switch(node.op){
 case "Pulse":v=f(0.5+0.5*Math.cos(6.283*t));break;
 case "Bass":case "Treble":v=f(clamp(Math.sqrt(m.bands?.[node.op==="Bass"?0:12]||0)*5));break;
 case "Reverse RGB":v=[c[2],c[1],c[0]];break;
 case "Invert":v=c.map(x=>255-x);break;
 case "Sparkle":v=f(Math.sin(Math.floor(t*12)+p.local*219)>0.93?1:0.08);break;
 case "Threshold":v=f(Math.max(...c)>110?1:0);break;
 case "Tint":v=c.map((n,i)=>n*l.c2[i]/255);break;
 case "RPM":v=f(clamp((m.temp?.rpm||0)/2000));break;
 case "Battery":v=f(p.route<(m.battery??100)/100?1:0);break;
 case "Screen":v=m.grid?.[cell(p,8,5)]||m.screen||c;break;
 case "Media":v=l.bitmap?c:[0,0,0];break;
 case "Event":{
 const e=m.events?.[node.source];
 v=e&&t-e.at<e.duration?e.rgb.map(x=>x*(p.route<e.level?1:0)):[0,0,0];break;
 }}
 c=c.map((x,i)=>x+(v[i]-x)*w)
 }
 return c;
}
export function calibrate(d,n){
 if(!d.order&&!d.red&&!d.green&&!d.blue&&d.red!==0&&d.green!==0&&d.blue!==0)return n;
 const values=[n>>>16,n>>>8&255,n&255].map((v,i)=>Math.round(clamp(v*([d.red,d.green,d.blue][i]??100)/100,255)));
 return Array.from(d.order||"RGB").reduce((a,k)=>a*256+values["RGB".indexOf(k)],0);
}
export function limit(out,watts){
 let demand=0;for(const pixels of Object.values(out))for(const n of pixels)demand+=(n>>>16)+(n>>>8&255)+(n&255);
 const estimate=demand/255*0.1;
 if(watts>0&&estimate>watts){
 const scale=watts/estimate;
 for(const arr of Object.values(out))for(let i=0;i<arr.length;i++){const n=arr[i];arr[i]=Math.floor((n>>>16)*scale)*65536+Math.floor((n>>>8&255)*scale)*256+Math.floor((n&255)*scale)}
 }
 return estimate;
}
