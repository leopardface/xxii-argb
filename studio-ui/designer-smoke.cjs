const {chromium}=require("playwright"),assert=require("node:assert/strict");
(async()=>{
const b=await chromium.launch({executablePath:process.env.CHROME||undefined});
try{
const p=await b.newPage({viewport:{width:1280,height:850}}),errors=[];
p.on("pageerror",e=>{errors.push(e.message);console.log(e.message)});p.setDefaultTimeout(4000);
await p.addInitScript(()=>{
 window.ipc={postMessage(s){
 const {cmd,data}=JSON.parse(s);
 if(cmd==="ready")setTimeout(()=>window.receive({init:true,offline:false,models:[],project:JSON.parse(sessionStorage.state||"null")}),1);
 if(cmd==="save")sessionStorage.state=JSON.stringify(data);
 if(cmd==="design"){
  const response=data.list?{models:["local-test"]}:{layers:[{effect:"Fireworks",target:"ram",colors:["#abcdef"],speed:35}]};
  setTimeout(()=>window.receive({design:{id:data.id,...response}}),10)
 }
 }};
});
await p.goto("file://"+__dirname+"/index.html");
const act=k=>p.locator('[data-a="'+k+'"]').first().click(),state=()=>p.evaluate(()=>JSON.parse(sessionStorage.state));
await act("page:9");await act("designer");const orig=await state();
await p.click('[data-example="1"]');await p.click("#generateDesign");
assert.equal(await p.locator("#designLayers div").count(),3);
if(process.env.SHOTS)await p.screenshot({path:process.env.SHOTS+"/design.png"});
await p.fill("#designPrompt","make layer 1 slower");await p.click("#generateDesign");
await p.fill("#designPrompt","make RAM pink");await p.click("#generateDesign");
await p.click("#undoDesign");assert.deepEqual(await state(),orig);
await p.fill("#designName","New storm");await p.click("#saveDesign");
await p.waitForFunction(()=>JSON.parse(sessionStorage.state).profiles.at(-1).name==="New storm");
let s=await state();assert.equal(s.slot,orig.slot);const ls=s.profiles.at(-1).layers;
assert.equal(ls[0].speed,20);assert.equal(ls[1].a,"#9c39ff");assert.equal(ls[2].nodes[0].op,"Bass");
await act("designer");await p.selectOption("#interpreter","local");await p.waitForSelector("#localModel option",{state:"attached"});
await p.fill("#designPrompt","Fireworks on the RAM");await p.click("#generateDesign");
await p.waitForSelector("#designLayers div");await p.click("#applyDesign");
await p.waitForFunction(()=>JSON.parse(sessionStorage.state).slot===4);
s=await state();assert.equal(s.profiles[4].layers[0].mode,73);
await p.reload();await act("page:9");await act("designer");
await p.setViewportSize({width:780,height:520});
await p.click('[data-example="0"]');await p.click("#generateDesign");
assert(await p.evaluate(()=>document.querySelector("dialog").scrollWidth<=document.querySelector("dialog").clientWidth+1));
await p.click("#designClose");assert.equal((await state()).profiles.length,5);
assert.deepEqual(errors,[]);console.log("Draft isolation, refinement, undo, save, mock AI, apply, reload and compact layout passed.");
}finally{await b.close()}
})()
