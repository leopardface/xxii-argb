const {chromium}=require("playwright"),assert=require("node:assert/strict");
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROME||undefined});
 try {
 const p=await b.newPage({viewport:{width:1380,height:940}}),errors=[];
 p.on('pageerror',e=>{errors.push(e.message);console.log(e.message)});
 p.setDefaultTimeout(5000);
 await p.addInitScript(()=>{
   window.sent={};
   window.ipc={postMessage(json){
    const {cmd,data}=JSON.parse(json);window.sent[cmd]=data;
    if(cmd==='ready')setTimeout(()=>window.receive({init:true,addons:Array(9).fill(sessionStorage.workspace?"installed":"missing"),offline:false,models:[],project:JSON.parse(sessionStorage.workspace||"null")}),1)
   }};
 });
 const outputs=[
  {vendor:3,name:"Gigabyte · motherboard zones",key:"fusion-0102",index:0,n:2,kind:0},
  {vendor:4,name:"Mystic Light · MB",key:"msi-4d42",index:0,n:1,kind:11},
  {vendor:5,name:"G HUB · keyboard matrix",key:"logi-21x6",index:0,n:126,kind:5},
  {vendor:6,name:"Windows · Mouse",key:"lamp-1-4",index:0,n:4,kind:6},
 ...["steel-all","wled-192.168.1.123-60","govee-ip","hue-ip-1","cm-10"].map((key,i)=>({key,vendor:7+i,name:key,index:0,n:i===1?60:1,kind:i===1?0:11}))];
 const discover=arr=>p.evaluate(outputs=>window.receive({hardware:{outputs,counts:null,status:Array.from({length:12},(_,i)=>[i>2,i>2?"Test fixture":"Offline"])}}),arr);
 const click=a=>p.locator('[data-a="'+a+'"]').first().click();
 await p.goto('file://'+__dirname+'/index.html');
 await click("page:3");
 assert.deepEqual(await p.evaluate(()=>window.sent.config.vendors),[false,false,false]);
 assert.equal(await p.locator('[data-k="vendor.3"]').count(),0);
 await click("manageAdapters");await click("download:0");
 assert.deepEqual(await p.evaluate(()=>window.sent.adapter),{action:"download",id:0,input:""});
 await p.evaluate(()=>window.receive({addons:Array(9).fill("installed")}));
 await p.evaluate(()=>window.receive({addons:Array(9).fill("missing")}));
 const chooser=p.waitForEvent('filechooser');await click("install:3");
 await (await chooser).setFiles({name:"xxii_windows.dll",mimeType:"application/octet-stream",buffer:Buffer.from("fixture")});
 await p.waitForFunction(()=>window.sent.adapter?.action==="install");
 assert.deepEqual(await p.evaluate(()=>window.sent.adapter),{action:"install",id:3,input:Buffer.from("fixture").toString("base64")});
 await p.evaluate(()=>window.receive({addons:Array(9).fill("installed")}));
 await click("setupAdapter:5");
 await p.fill("#adapterIp","192.168.1.123");
 await p.locator("dialog form button.primary").click();
 const req=await p.evaluate(()=>window.sent.adapter);
 assert.equal(req.action,"configure");assert.equal(req.id,5);assert.deepEqual(JSON.parse(req.input),{ip:"192.168.1.123",count:60});
 await p.evaluate(()=>window.receive({addons:Array(9).fill("installed")}));
 await click("remove:1");assert.equal(await p.evaluate(()=>window.sent.adapter.action),"remove");
 await p.evaluate(()=>window.receive({addons:Array(9).fill("installed")}));await click("page:3");
 if(process.env.SHOTS)await p.screenshot({path:process.env.SHOTS+'/connections.png'});
 for(let i=11;i>=3;i--)await p.locator('[data-k="vendor.'+i+'"]').check();
 await p.locator('[data-k="s.logiKeyboard"]').check();
 assert.deepEqual(await p.evaluate(()=>window.sent.config.vendors),[false,false,false,true,true,true,true,true,true,true,true,true]);
 await discover(outputs);
 for(let i=0;i<outputs.length;i++){
   const o=outputs[i];
   assert.equal(await p.evaluate(k=>window.sent.frame?.[k],o.key),undefined);
   await click("addOutput:"+i);
   await p.waitForFunction(o=>window.sent.frame?.[o.key]?.length===o.n,o);
   await click("page:3");
 }
 await click("identifyAll");
 await p.waitForFunction(()=>window.sent.frame["fusion-0102"].every(c=>c===0x504030));
 await p.waitForFunction(()=>window.sent.frame["msi-4d42"].every(c=>c===0x504030));
 await click("identifyAll");
 await click("probe:0");
 await p.waitForFunction(()=>window.sent.frame["fusion-0102"].every(c=>c===0x605030));
 await click("page:8");
 assert.equal(await p.locator('#advancedEffects .route').count(),9);
 await click("page:6");await click("pref:1");
 await p.selectOption('[data-k="s.fusionHz"]','10');
 assert.equal(await p.evaluate(()=>window.sent.config.fusionHz),10);
 await p.waitForFunction(()=>window.sent.save?.settings.fusionHz===10);
 await p.evaluate(()=>sessionStorage.workspace=JSON.stringify(window.sent.save));
 await p.reload();await click('page:3');
 await discover(outputs.slice().reverse());
 await p.waitForFunction(arr=>arr.every(o=>window.sent.frame?.[o.key]?.length===o.n),outputs);
 await click('power');
 await p.waitForFunction(arr=>arr.every(o=>window.sent.frame[o.key].every(c=>c===0)),outputs);
 await p.setViewportSize({width:780,height:520});
 assert(await p.evaluate(()=>document.querySelector('.scroll').scrollWidth<=document.querySelector('.scroll').clientWidth));
 assert.deepEqual(errors,[]);console.log("Nine output providers, opt-in routing, saved mappings, reordering, limits and blackout passed");
 }finally{await b.close()}
})()
