import bytes from "./motion-data.js";
import {classicColours,compileMap,makeMap,sample} from "./ramp.js";
const kernel = globalThis.nativeMotion || new WebAssembly.Instance(
  new WebAssembly.Module(Uint8Array.from(atob(bytes), c=>c.charCodeAt(0)))
).exports.motion;
export const motionDefaults = Array.from({length:22},(_,i)=>compileMap(makeMap(classicColours({},56+i),56+i)));
export function motionPixel(l,t,v,m,x,y,z) {
  const speed=0.18+0.014*l.speed, time=t*speed*(l.reverse?-1:1);
  const path=l.mode===65&&Array.isArray(l.path)?l.path:[], slot=path.indexOf(v.d?.id);
  if(l.mode===65 && path.length && slot<0)return [0,0,0];
  const local=v.local||0;
  const u=path.length && slot>=0?(slot+local)/path.length:v.route??local;
  const age=m.impact==null?(m.bands?2:(t*speed)%1):(t-m.impact)*speed;
  if(l.mode===67&&m.cursor){x-=m.cursor[0]-0.5;y-=m.cursor[1]-0.5}
  const energy=l.mode===74?(m.bands?Math.min(1,Math.sqrt(m.bands[Math.floor(local*16)]||0)*6):0.55):age;
  const packed=kernel(l.mode,x-0.5,y-0.5,z,u,time,energy);
  const colour=sample(l.ramp||motionDefaults[l.mode-56],(packed>>8)/255);
  const intensity=(packed&255)/255*l.brightness/100;
  return colour.map(n=>n*intensity);
}
export function detectBass(m,t) {
  const level=m.bands?.[0]||0;
  if(level>0.035 && level>(m.low||0)*1.18 && t-(m.impact??-1)>0.23)m.impact=t;
  m.low=level;
}
