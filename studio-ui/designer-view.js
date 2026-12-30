import {keyValue} from "./creative.js";
import {interpret,materialize,modelRequest} from "./designer.js";
import {compose,rgb} from "./engine.js";
import {compileMap} from "./ramp.js";

let reply,requestId=0;
export function receiveDesign(data){reply?.(data)}
const samples=[
 ["Storm","Slow blue clouds on the front fans, white lightning across the PC, purple rain on RAM"],
 ["Bass","Blue waves across the fans, purple rain on RAM, white flash on bass hits"],
 ["Reactor","A nuclear reactor charging up, then exploding into a rainbow"]
];
export function openDesigner({dialog,devices,pos,selection,send,local,save,setup}){
 dialog.innerHTML='<div id="designer">'+
 '<header><div><small>CREATIVE STUDIO</small><h2>Ask for an effect</h2></div><button id="designClose" aria-label="Close">✕</button></header>'+
 '<div class="designGrid"><section><label>Interpreter<select id="interpreter"><option value="rules">Offline · built-in effects</option><option value="local" '+(local?"":"disabled")+'>Local AI · Ollama</option></select></label>'+
 '<div id="modelBox" hidden><div class="row"><select id="localModel" aria-label="Installed model"></select><button id="refreshModels">Refresh</button></div><p>Uses the prompt, draft and layout on this PC. Saving or closing stops the session XXII started.</p><button id="setupAI" type="button">Local AI settings</button></div>'+
 '<label for="designPrompt">Describe the lighting</label><textarea maxlength="900" id="designPrompt" rows="4" placeholder="Blue waves on the fans, purple rain on RAM and a white flash on bass hits"></textarea>'+
 '<div class="designSamples">'+samples.map(([name],i)=>'<button data-example="'+i+'">'+name+'</button>').join("")+'</div>'+
 '<div class="row"><button class="primary grow" id="generateDesign">Preview</button><button id="undoDesign" disabled>Undo</button><button id="clearDesign">Reset</button></div>'+
 '<p id="designInfo" role="status">Pick an example or write your own. Use a layout name to target one device.</p></section>'+
 '<section><div class="row"><b>Layout preview</b><small id="designCount"></small></div><canvas width="720" height="418" aria-label="Simulated LED lighting"></canvas>'+
 '<p id="designHint">Your current lighting stays active.</p><div id="designLayers"></div></section></div>'+
 '<footer><label>New profile name<input id="designName" maxlength="48" placeholder="My effect"></label><button id="saveDesign" disabled>Save only</button><button class="primary" id="applyDesign" disabled>Save &amp; apply</button></footer></div>';
 const $=s=>dialog.querySelector(s),box=$("#designer"),info=$("#designInfo"),prompt=$("#designPrompt"),mode=$("#interpreter"),model=$("#localModel");
 const history=[],canvas=$("canvas"),ctx=canvas.getContext("2d");
 let draft=[],render=[],busy=false,waiting=0,paused=false,epoch=performance.now();
 const dots=pos.filter((_,i)=>i%Math.max(1,Math.ceil(pos.length/3000))===0).map(p=>({p,x:p.x*850+p.z*85,y:p.y*840-p.z*60}));
 const xs=dots.map(v=>v.x),ys=dots.map(v=>v.y);
 const left=Math.min(...xs),top=Math.min(...ys),w=Math.max(...xs)-left,h=Math.max(...ys)-top;
 const scale=Math.min(672/Math.max(w,1),370/Math.max(h,1));
 for(const d of dots){d.x=360+(d.x-left-w/2)*scale;d.y=209+(d.y-top-h/2)*scale}
 function paint(){
  if(!box.isConnected||!dialog.open||document.hidden||paused)return;
  const time=(performance.now()-epoch)/1000,beat=time%1.4;
  const m={bands:[0.14*Math.exp(-beat*12)],impact:time-beat};
  ctx.fillStyle="#0b0c10";ctx.fillRect(0,0,720,418);
  for(const l of render)l.alpha=l.baseAlpha*keyValue(l,time);
  for(const d of dots){
   const c=compose(render,time,d.p,m);
   const color="rgb("+c.map(v=>Math.max(0,Math.min(255,Math.round(v)))).join(",")+")";
   ctx.fillStyle=render.length&&Math.max(...c)>3?color:"#30313b";
   ctx.beginPath();ctx.arc(d.x,d.y,3.5,0,Math.PI*2);ctx.fill();
   if(render.length&&Math.max(...c)>30){ctx.globalAlpha=0.15;ctx.beginPath();ctx.arc(d.x,d.y,8,0,Math.PI*2);ctx.fill();ctx.globalAlpha=1}
  }
  if(!render.length)paused=true;
 }
 function controls(){
  $("#generateDesign").disabled=busy||(mode.value==="local"&&!model.value);
  $("#generateDesign").textContent=busy?"Waiting…":draft.length?"Refine":"Preview";
  $("#applyDesign").disabled=$("#saveDesign").disabled=busy||!draft.length;
  $("#undoDesign").disabled=busy||!history.length;
  $("#clearDesign").disabled=busy;
  for(const b of box.querySelectorAll("[data-example]"))b.disabled=busy;
  $("#refreshModels").disabled=busy;
  $("#designCount").textContent=pos.length+" LEDs";
 }
 function show(next,record=true){
  const layers=materialize(next,devices,pos,selection);
  if(record&&draft.length){history.push(draft);if(history.length>12)history.shift()}
  draft=next;epoch=performance.now();
  render=layers.map(l=>({...l,baseAlpha:l.alpha,mask:l.target?new Set(l.target):null,c1:rgb(l.a),c2:rgb(l.b),ramp:compileMap(l.colourMaps?.[l.mode])}));
  $("#designLayers").replaceChildren();
  layers.forEach((l,i)=>{
   const row=document.createElement("div"),swatch=document.createElement("i"),desc=document.createElement("span");
   const target=next[i].target;
   const name=target.startsWith("@")?devices.find(d=>"@"+d.id===target)?.name:target;
   const colors=next[i].colors;
   swatch.style.background=colors.length>1?"linear-gradient(120deg,"+colors.join(",")+")":colors[0]||"linear-gradient(120deg,#66dfff,#be67ff,#ff4957)";
   desc.textContent=(i+1)+". "+(l.keys?"Step "+next[i].step+" · ":"")+l.name+" · "+name+" · "+l.brightness+"%";
   row.append(swatch,desc);$("#designLayers").append(row);
  });
  $("#designHint").textContent=layers.some(l=>l.nodes||[62,74].includes(l.mode))?"Simulated beat here. Live output uses PC audio.":"Preview only · current lighting unchanged.";
  if(!$("#designName").value.trim())$("#designName").value=layers[0].name+" mix";
  info.textContent="Try “make layer 1 slower”, “make RAM pink” or “add white sparks”. Reset starts a new design.";
  prompt.value="";prompt.placeholder="Describe a change…";
  paused=false;paint();controls();
 }
 function submit(data){
  busy=true;waiting=++requestId;controls();
  info.textContent=data.list?"Starting Local AI and checking models…":"Creating layers with Ollama…";
  send("design",{id:waiting,...data});
 }
 reply=data=>{
  if(!waiting||data.id!==waiting||!box.isConnected)return;
  busy=false;waiting=0;
  try{
   if(data.error)throw Error(data.error);
   if(data.models){
    model.replaceChildren(...data.models.map(m=>new Option(m,m)));
    if(data.models.includes("qwen2.5:3b"))model.value="qwen2.5:3b";
    info.textContent=data.models.length?"Choose a local model and describe your effect.":"No models found. Open Local AI settings to download Qwen.";
   }else show(data.layers);
  }catch(e){info.textContent=e.message}
  controls();
 };
 let session=false;
 function stop(){
  if(session){session=false;send("aiClose")}
  waiting=0;busy=false;
 }
 $("#setupAI").onclick=()=>{stop();dialog.close();setup()};
 function list(){session=true;model.replaceChildren();submit({list:true})}
 mode.onchange=()=>{busy=false;waiting=0;$("#modelBox").hidden=mode.value!=="local";
 if(mode.value==="local")list();else{stop();info.textContent="Offline mode uses the built-in effect library.";controls()}};
 $("#refreshModels").onclick=list;
 function reset(){
  waiting=0;busy=false;draft=[];render=[];history.length=0;prompt.value="";prompt.placeholder="Describe your lighting…";$("#designName").value="";
  $("#designLayers").replaceChildren();$("#designHint").textContent="Your current lighting stays active.";
  info.textContent="Describe a new effect.";paused=false;paint();controls();
 }
 $("#clearDesign").onclick=reset;
 $("#undoDesign").onclick=()=>show(history.pop(),false);
 for(const b of box.querySelectorAll("[data-example]"))b.onclick=()=>{reset();prompt.value=samples[+b.dataset.example][1];prompt.focus()};
 $("#generateDesign").onclick=()=>{
  const input=prompt.value.trim();
  if(!input){info.textContent="Enter a description first.";return}
  try{
   if(mode.value==="local")submit({model:model.value,...modelRequest(input,devices,draft)});
   else show(interpret(input,devices,draft));
  }catch(e){info.textContent=e.message}
 };
 prompt.onkeydown=e=>{if(e.key==="Enter"&&(e.ctrlKey||e.metaKey))$("#generateDesign").click()};
 function commit(apply){
  try{
   const layers=materialize(draft,devices,pos,selection);
   save({name:$("#designName").value.trim()||"My effect",exe:"",layers},apply);
   stop();dialog.close();
  }catch(e){info.textContent=e.message}
 }
 $("#applyDesign").onclick=()=>commit(true);
 $("#saveDesign").onclick=()=>commit(false);
 $("#designClose").onclick=()=>dialog.close();
 dialog.showModal();controls();paint();prompt.focus();
 const timer=setInterval(()=>{if(!paused)paint()},83);
 dialog.addEventListener("close",()=>{stop();clearInterval(timer);reply=null;waiting=0},{once:true});
}
