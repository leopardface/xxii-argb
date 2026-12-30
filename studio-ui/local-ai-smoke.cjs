const {chromium}=require("playwright"),assert=require("node:assert/strict");
(async()=>{
const b=await chromium.launch({executablePath:process.env.CHROME||undefined});
try{
const p=await b.newPage({viewport:{width:1280,height:850}}),errors=[];
p.on("pageerror",e=>{errors.push(e.message);console.log(e.message)});p.setDefaultTimeout(4000);
await p.addInitScript(()=>{
 window.calls=[];
 window.ipc={postMessage(s){
 const {cmd,data}=JSON.parse(s);
 window.calls.push({cmd,data});
 if(cmd==="ready")setTimeout(()=>window.receive({init:true,offline:false,models:[],project:JSON.parse(sessionStorage.state||"null")}),1);
 if(cmd==="save")sessionStorage.state=JSON.stringify(data);
 if(cmd==="design"){
  const response=data.list?{models:["other","qwen2.5:3b"]}:{layers:[{effect:"Fireworks",target:"ram",colors:["#abcdef"],speed:35}]};
  setTimeout(()=>window.receive({design:{id:data.id,...response}}),10)
 }
 }};
});
await p.goto("file://"+__dirname+"/index.html");
const act=k=>p.locator('[data-a="'+k+'"]').first().click(),state=()=>p.evaluate(()=>JSON.parse(sessionStorage.state));
const status=(busy,message)=>p.evaluate(aiSetup=>window.receive({aiSetup}),{busy,message});
const count=cmd=>p.evaluate(cmd=>calls.filter(c=>c.cmd===cmd).length,cmd);
await act("page:6");await act("pref:5");
assert.equal(await count("design"),0);assert.equal(await count("aiSetup"),0);
await act("aiInstall");await status(true,"Downloading · 45%");
assert.equal(await p.locator(".aiStatus progress").getAttribute("value"),"45");
await act("aiCancel");assert.equal(await count("aiCancel"),1);
await status(false,"Cancelled");await act("aiCheck");
assert.deepEqual(await p.evaluate(()=>calls.filter(c=>c.cmd==="aiSetup").map(c=>c.data)),["download","check"]);
await status(false,"Ready");await act("aiOpen");
async function start(){
 await p.selectOption("#interpreter","local");
 await p.waitForFunction(()=>document.querySelector("#localModel")?.value==="qwen2.5:3b");
}
let closed=0;
async function stopped(){
 await p.waitForFunction(n=>calls.filter(c=>c.cmd==="aiClose").length>=n,++closed);
 assert.equal(await count("aiClose"),closed);
}
await start();await p.selectOption("#interpreter","rules");await stopped();
await start();await p.click("#designClose");await stopped();
for(const action of ["saveDesign","applyDesign","escape","setupAI"]){
 await act("designer");await start();
 if(action==="escape")await p.keyboard.press("Escape");
 else if(action==="setupAI")await p.click("#setupAI");
 else{
  await p.fill("#designPrompt","Fireworks on RAM");await p.click("#generateDesign");
  await p.waitForSelector("#designLayers div");await p.fill("#designName",action);
  await p.click("#"+action);
  await p.waitForFunction(name=>JSON.parse(sessionStorage.state).profiles.at(-1).name===name,action);
 }
 await stopped();
}
await p.waitForSelector('[data-a="aiInstall"]');
assert.equal(await count("aiClose"),6);assert.deepEqual(errors,[]);
console.log("Setup, cancellation, default model, shutdown and both save paths passed with simulated host.");
}finally{await b.close()}
})()
