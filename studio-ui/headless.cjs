// Reuse the editor's routing, position and Deck code without a DOM or any browser APIs.
const fs=require("fs"), src=fs.readFileSync("main.js","utf8");
function section(start,end){
 const i=src.indexOf(start), j=src.indexOf(end,i+start.length);
 if(i<0||j<0)throw Error(start);
 return src.slice(i,j);
}
const shared=[
 section("function geometry()", "let mappingPreview"),
 section("function boundFrame()", "let fpsAt"),
 section("const powerKeys", "function powerRow"),
 section("function command(c)", "function renderStats"),
 "function footer(){"+section("  let status = {","  let count = S.devices.filter")+"}",
 "function render(t){"+section("  const ls = profile().layers.map","  if (previewVisible() && t - lastPreview")+ `
 for(const p of pos){
   const col=S.on && enabled(p.d)?compose(ls,t,p,metrics):[0,0,0];
   lit.set(p.key,"#"+col.map(n=>clamp(Math.round(n),0,255).toString(16).padStart(2,"0")).join(""));
 }
 return boundFrame().out;
 }`
].join("\n");
let code=fs.readFileSync("headless.js","utf8").replace("/* shared */",shared);
fs.writeFileSync("../src/background.js",require("esbuild").buildSync({
 stdin:{contents:code,resolveDir:__dirname},bundle:true,write:false,minify:true,
 define:{"globalThis.nativeMotion":"nativeMotion"},target:"es2022"
}).outputFiles[0].text);
