const {chromium}=require("playwright"),assert=require("node:assert/strict");
(async()=>{
const b=await chromium.launch({executablePath:process.env.CHROME||undefined});
try{
let p=await b.newPage({viewport:{width:1300,height:850}});p.setDefaultTimeout(4000);
const errors=[];p.on("pageerror",e=>errors.push(e.message));
await p.goto("file://"+__dirname+"/index.html");
const click=a=>p.locator('[data-a="'+a+'"]').first().click();
await click("page:2");
for(let i=56;i<=77;i++)await p.locator('[data-k="l.mode"]').selectOption(String(i));
await p.locator('[data-k="l.mode"]').selectOption("65");await click("route:2");await click("route:0");
assert(await p.evaluate(()=>{const s=JSON.parse(localStorage.xxii);return s.profiles[0].layers[0].path.join() === [s.devices[2].id,s.devices[0].id].join()}));
await click("page:6");await click("pref:2");await p.evaluate(()=>window.receive({stats:{cpu:5,gpu:10,ram:40,game:true,ms:[0.19,null,0.41]}}));
console.log(await p.locator('#stats').innerText());
await p.reload();await click("page:2");assert.equal(await p.locator('[data-k="l.mode"]').inputValue(),"65");assert.deepEqual(errors,[]);console.log('All new effects selectable, custom path saved and restored.');
}finally{await b.close()}
})()
