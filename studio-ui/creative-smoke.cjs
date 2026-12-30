const {chromium}=require('playwright'),assert=require('node:assert/strict');
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROME||undefined});
 try{
 const p=await b.newPage({viewport:{width:1380,height:840}}),errors=[];
 p.setDefaultTimeout(4000);p.on('pageerror',e=>{console.log(e.message);errors.push(e)});
 await p.goto('file://'+__dirname+'/index.html');
 const act=k=>p.locator('[data-a="'+k+'"]').first().click(),state=()=>p.evaluate(()=>JSON.parse(localStorage.xxii));
 await act('page:9');await act('gallery');await p.locator('[data-gallery="73"]').click();
 await p.locator('.curve').click({position:{x:45,y:45}});
 await act("nodeNew");await p.selectOption("#nextNode","Bass");await act("nodeNew");await act("nodeUp:1");
 await act('folderNew');await p.locator('dialog .primary').click();
 const png=await p.locator("#flat").screenshot();
 await p.locator("#creativeFile").setInputFiles({name:"test.png",mimeType:"image/png",buffer:png});
 await p.waitForFunction(()=>JSON.parse(localStorage.xxii).profiles[0].layers[0].media);
 await p.reload();await act("page:9");
 const s=await state(),l=s.profiles[0].layers[0];
 assert.equal(l.mode,73);assert.equal(l.nodes[0].op,"Bass");assert.equal(l.keys.length,1);assert.ok(s.folders[l.folder]);assert.equal(l.media.frames[0].length,2304);
 await act("page:6");await act("pref:2");await act("benchmark");await p.locator("dialog .primary").click();
 assert.deepEqual(errors,[]);console.log("Gallery, timeline, nodes, folders, media, benchmark passed");
 }finally{await b.close()}
})()
