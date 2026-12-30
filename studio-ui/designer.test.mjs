import {test} from "node:test";
import assert from "node:assert/strict";
import {interpret,materialize,modelRequest} from "./designer.js";
import {defaults,points,compose,rgb,names} from "./engine.js";
import {keyValue,flags} from "./creative.js";
import {compileMap,validMaps} from "./ramp.js";
const {devices}=defaults();
const pos=devices.flatMap(d=>points(d).map(p=>({...p,d})));
const ask=(text,previous)=>interpret(text,devices,previous);
const make=plan=>materialize(plan,devices,pos);
test("multi layer colours and location",()=>{
 const plan=ask("Slow blue and purple waves on front fans and green rain on RAM, white flash on bass hits");
 const layers=make(plan);
 assert.deepEqual(layers.map(l=>l.mode),[40,10,0]);
 assert.equal(layers[0].target.length,66);assert.equal(layers[1].target.length,40);
 assert.deepEqual(plan[0].colors,["#1664ff","#9c39ff"]);
 assert.equal(layers[0].speed,12);assert.equal(flags(layers).audio,true);
 assert.ok(layers.every(l=>validMaps(l.colourMaps)));
});
test("targeted refinements are immutable",()=>{
 const a=ask("waves on fans, red rain on ram");
 const b=ask("make layer 1 slower",a);
 const c=ask("make ram pink",b);
 assert.equal(a[0].speed,32);assert.equal(c[0].speed,20);assert.deepEqual(c[1].colors,["#ff409b"]);
 assert.equal(ask("add white sparks",c).length,3);
 assert.equal(ask("remove layer 2",c).length,1);
 assert.throws(()=>ask("remove the keyboard",c));assert.throws(()=>ask("remove lightning",c));
});
test("reactor to fireworks uses timed editable layers",()=>{
 const [one,two]=make(ask("A nuclear reactor charging up, then exploding into a rainbow"));
 assert.equal(two.mode,73);assert.equal(two.period,8);assert.equal(keyValue(one,2),1);assert.equal(keyValue(one,6),0);assert.equal(keyValue(two,6),1);
 assert.equal(two.colourMaps[73].stops.length,7);
});
test("invalid colours, absent devices and oversized model outputs are rejected",()=>{
 const r={effect:"Solid",target:"all",colors:["#aaccee"]};
 for(const bad of [{target:"does not exist"},{colors:["<test>"]},{speed:"slow"},{effect:"untrusted"},{effect:"Screen sync"}])assert.throws(()=>make([{...r,...bad}]));
 assert.throws(()=>make(Array(13).fill(r)));assert.throws(()=>make(ask("waves on selected LEDs")));
 const l=make([{...r,brightness:258,media:{frames:["invalid"]},nodes:[{op:"Screen"}]}])[0];
 assert.equal(l.brightness,100);assert.equal(l.media,undefined);assert.equal(l.nodes,undefined);
});
test("selection and named device targeting",()=>{
 const key=pos[0].key;
 assert.deepEqual(materialize(ask("gold on selected LEDs"),devices,pos,[key])[0].target,[key]);
 assert.equal(make(ask("white on Front 1"))[0].target.length,22);
 assert.deepEqual(ask("black hole")[0].colors,[]);
 assert.equal(make(ask("fire and ice"))[0].mode,64);
 assert.equal(make(ask("wave at 30% brightness from right to left"))[0].angle,180);
 assert.equal(make(ask("wave at 30% brightness"))[0].brightness,30);
});
test("model context excludes unrelated device settings",()=>{
 const data=modelRequest("wave",[{...devices[0],secret:"fake",out:"private-key"}],[]);
 assert.doesNotMatch(JSON.stringify(data),/private-key|fake/);
 assert.equal(data.format.properties.layers.maxItems,12);
});
test("all allowed effect IDs support drafting",()=>{
 const choices=modelRequest("wave",devices,[]).format.properties.layers.items.properties.effect.enum;
 for(const effect of choices){
  const l=make([{effect,target:"all",colors:["#cc88aa"]}])[0];
  assert.equal(names[l.mode],effect);
  const pt={...pos[0],local:.3,x:.25,y:.75,z:.1,route:.1};
  const values=compose([{...l,c1:rgb(l.a),c2:rgb(l.b),ramp:compileMap(l.colourMaps[l.mode])}],1,pt,{bands:[.1],impact:.7});
  assert.ok(values.every(Number.isFinite),effect);
 }
});
test("shared target groups and rain direction",()=>{
 assert.deepEqual(ask("make the keyboard and mouse blue").map(r=>r.target),["keyboard","mouse"]);
 assert.equal(ask("purple rain falling down RAM")[0].angle,0);
 assert.equal(ask("purple rain upwards on RAM")[0].angle,180);
});
