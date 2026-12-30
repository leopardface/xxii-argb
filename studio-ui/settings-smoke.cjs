const { chromium }=require("playwright"),assert=require("node:assert/strict");
(async()=>{
const b=await chromium.launch({executablePath:process.env.CHROME||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader']});
try{
 const p=await b.newPage(),errors=[];
 p.setDefaultTimeout(4000);p.on('pageerror',e=>errors.push(e.message));
 await p.goto("file://"+__dirname+"/index.html");
 const click=k=>p.locator('[data-a="'+k+'"]').first().click();
 await click('page:6');
 await p.evaluate(()=>window.receive({stats:{cpu:5,gpu:10,ram:40,game:true,ms:[0.19,null,0.41]}}));
 for(const [width,height] of [[1320,900],[780,520]]){
  await p.setViewportSize({width,height});
  for(let i=0;i<5;i++){
   await click('pref:'+i);
   assert.equal(await p.locator('.prefNav [aria-pressed="true"]').getAttribute('data-a'),'pref:'+i);
   assert(await p.evaluate(()=>document.querySelector('.scroll').scrollWidth<=document.querySelector('.scroll').clientWidth));
   if(process.env.SHOTS)await p.screenshot({path:process.env.SHOTS+'/settings'+width+'-'+i+'.png'});
  }
 }
 await p.selectOption('[data-k="s.channel"]','beta');
 await click('pref:1');
 await p.selectOption('[data-k="s.razerHz"]','15');
 await p.locator('[data-k="s.fps"]').press('Home');
 await click('pref:2');
 await p.locator('[data-k="s.gaming"]').check();
 await click('pref:4');
 assert.equal(await p.locator('[data-k="s.channel"]').inputValue(),'beta');
 await click('pref:1');
 assert.equal(await p.locator('[data-k="s.razerHz"]').inputValue(),'15');
 assert.equal(await p.locator('[data-k="s.fps"]').inputValue(),'5');
 assert.deepEqual(errors,[]); console.log('Settings tabs and controls passed');
}finally{await b.close()}
})()
