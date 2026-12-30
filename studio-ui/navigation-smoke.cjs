const assert=require('node:assert/strict'),{chromium}=require('playwright');
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROME||undefined});
 try {
 const p=await b.newPage({viewport:{width:1400,height:900}}),errors=[];
 p.setDefaultTimeout(5000);
 p.on("pageerror",e=>errors.push(e.message));
 const go=n=>p.locator('nav [data-a="page:'+n+'"]').click();
 const accent=()=>p.evaluate(()=>document.documentElement.style.getPropertyValue('--red'));
 await p.goto('file://'+__dirname+'/index.html');
 await go(6);
 await p.locator('[data-k="s.highlight"]').fill('#45d4ff');
 assert.equal(await accent(),'#45d4ff');
 await p.reload();await go(2);assert.equal(await accent(),'#45d4ff');
 assert.equal(await p.locator('#fxTarget,.curve').count(),0);
 await p.locator('aside [data-a="new"]').click();
 await p.locator('[data-k="l.mode"]').selectOption('47');
 await p.locator('[data-p="accent"]').fill('#dd2299');
 await go(8);
 await p.locator('#fxTarget').selectOption('d0');
 assert.equal(await p.locator('.curve').count(),0);
 await go(9);
 await p.locator('.curve').click({position:{x:70,y:60}});
 assert.equal(await p.locator('#fxTarget').count(),0);
 for (const width of [1400,780]) {
  await p.setViewportSize({width,height:width===780?520:900});
  for (const n of [2,8,9]) {
   await go(n);
   assert.equal(await p.locator('aside .layer.sel').getAttribute('data-a'),'layer:1');
   assert(await p.locator('#flat').isVisible());
   if(process.env.SHOTS)await p.screenshot({path:process.env.SHOTS+'/tab-'+width+'-'+n+'.png'});
   assert(await p.evaluate(()=>['nav','aside'].every(k=>document.querySelector(k).scrollWidth<=document.querySelector(k).clientWidth+1)),String([width,n]));
  }
 }
 const l=await p.evaluate(()=>JSON.parse(localStorage.xxii).profiles[0].layers[1]);
 assert.equal(l.colourMaps[47].accent,'#dd2299');
 assert.equal(l.keys.length,1);assert(l.target.length);
 await go(6);await p.locator('[data-a="defaultHighlight"]').click();assert.equal(await accent(),'#fa4056');
 assert.deepEqual(errors,[]);console.log("Navigation, layer selection, targeting, timeline and both highlights passed");
 }finally{await b.close()}
})()
