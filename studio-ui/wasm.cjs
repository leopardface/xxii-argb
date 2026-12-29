const cp=require("child_process"),fs=require("fs");
cp.execFileSync("rustc",["--crate-type=cdylib","--target=wasm32-unknown-unknown","-C","opt-level=s","-C","strip=symbols","../src/motion.rs","-o","motion.wasm"]);
fs.writeFileSync("motion-data.js",'export default "'+fs.readFileSync("motion.wasm").toString("base64")+'";\n');
fs.unlinkSync("motion.wasm");
