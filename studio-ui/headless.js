import {fx,points,compose,clamp,names,rgb} from "./engine.js";
import {sample,compileMap} from "./ramp.js";
import {eqPoint,updateAudio} from "./mixer.js";
import {showLayout} from "./showcase.js";
import {motionDefaults,detectBass} from "./motion.js";
let S,active=0,room,hw,pos=[],metrics={keyT:-100,mouseT:-100},lastGame=0,
    sentStatus="",dirty=true,reply,live,lastApp,isolate,testEnd,pulseUntil;
const cache=new Map(),lit=new Map(),mode3=false,offline=false,page=-1;
const profile=()=>S.profiles[S.slot], layerNow=()=>profile().layers[active],
 output=d=>hw.outputs.find(o=>o.key===d.out),enabled=d=>!d.off&&!S.groups[d.group]?.off;
function toast(){}
function send(k,v){reply[k]=v}
function refresh(){dirty=true;reply.save=S}
function switchProfile(i){if(S.profiles[i]){S.slot=i;active=profile().layers.length-1;refresh()}}
/* shared */
// Reuse the exact physical address mapping, including mirrored cells and conflicts.
function plan(){
 pos.forEach((p,i)=>lit.set(p.key,"#"+(i+1).toString(16)));
 const layers=S.on?profile().layers.filter(l=>l.on):[];
 if(layers.some(l=>l.mode!==0&&l.mode!==30&&l.mode<56))return null;
 return {routes:boundFrame().out,count:pos.length,layers:layers.map(l=>{
   const ramp=compileMap(l.colourMaps?.[l.mode])||motionDefaults[l.mode-56];
   const layer={...l,c1:rgb(l.a),c2:rgb(l.b),ramp};
   const path=l.mode===65&&Array.isArray(l.path)?l.path:[];
   const mask=l.target?new Set(l.target):null;
   const ang=l.angle*Math.PI/180,cos=Math.cos(ang),sin=Math.sin(ang);
   return {mode:l.mode,blend:l.blend||"Normal",speed:(0.18+0.014*l.speed)*(l.reverse?-1:1),brightness:l.brightness/100,alpha:l.alpha/100,transparent:l.transparentBlack!==false,
    palette:l.mode>=56?Array.from({length:256},(_,i)=>sample(ramp,i/255)):[],
    pts:pos.map(v=>{
      if(!enabled(v.d)||mask&&!mask.has(v.key))return null;
      if(l.mode<56)return [...fx(layer,0,v,metrics),0];
      const slot=path.indexOf(v.d.id);
      if(path.length&&slot<0)return l.transparentBlack===false?[0,0,0,-1]:null;
      const x=v.x-(l.centre?0.5+l.centre[0]/850:l.origin/100),
        y=l.centre?(v.y*840-240-l.centre[1])/850:v.y-0.5;
      return [(x*cos+y*sin)*l.density/100,(-x*sin+y*cos)*l.density/100,
       l.centre?(v.z-l.centre[2]/500)*5/8.5*l.density/100:v.z/3,
       path.length?(slot+v.local)/path.length:v.route];
    })};
 })};
}
let native=false;
globalThis.step=(input,t,paint)=>{
 const v=JSON.parse(input);
 reply={};
 if(v.init){S=v.project;active=v.active;live=S.settings.live!==false;room=v.room;hw=v.hardware;geometry()}
 if(v.room)room=v.room;
 if(v.hardware){hw=v.hardware;dirty=true}
 if("gameFps" in v)lastGame=v.gameFps;
 if(v.app&&v.app!==lastApp&&v.app!=="xxii-argb.exe"){
   lastApp=v.app;const i=S.profiles.findIndex(p=>p.exe===lastApp);if(i>=0&&i!==S.slot)switchProfile(i);
 }
 if(v.metrics){Object.assign(metrics,v.metrics);metrics.received=t;
   if(metrics.key)metrics.keyT=t;if(metrics.mouse)metrics.mouseT=t;detectBass(metrics,t);reply.impact=metrics.impact}
 if(v.commands)v.commands.forEach(command);
 if(v.init||v.commands||v.room||v.app||"gameFps" in v)footer();
 if(dirty){
  let a=profile().layers.filter(l=>l.on).map(l=>l.mode);
  reply.flags={audio:S.on&&(a.includes(34)||a.includes(62)),temp:a.includes(37)||a.includes(38),input:a.includes(35)||a.includes(36),screen:a.includes(39)};
  reply.flags.sensors=Object.values(reply.flags).some(Boolean);
  reply.active=active;
 }
 if(paint&&live&&S.settings.vendors.some(Boolean)){
  if(dirty){reply.plan=plan();native=!!reply.plan;}
  if(!native&&(dirty||S.on&&profile().layers.some(l=>l.on&&![0,30].includes(l.mode))))reply.frame=render(t);
  dirty=false;
 }
 return JSON.stringify(reply);
}
