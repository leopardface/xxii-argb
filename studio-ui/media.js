export async function sampleMedia(file){
 const url=URL.createObjectURL(file),frames=[],canvas=document.createElement("canvas");
 canvas.width=24;canvas.height=16;
 const ctx=canvas.getContext("2d",{willReadFrequently:true});
 function add(x){
 ctx.clearRect(0,0,24,16);ctx.drawImage(x,0,0,24,16);
 const data=ctx.getImageData(0,0,24,16).data;
 let s="";for(let i=0;i<data.length;i+=4)s+=((1<<24)+(data[i]<<16)+(data[i+1]<<8)+data[i+2]).toString(16).slice(1);
 frames.push(s)
 }
 let fps=10;
 try{
 if(file.type.startsWith("video/")){
 const v=document.createElement("video");v.muted=true;v.preload="auto";v.src=url;
 const wait=key=>new Promise((ok,no)=>{const timer=setTimeout(()=>no(Error("Video decode timed out")),12000);v["on"+key]=()=>{clearTimeout(timer);ok()};v.onerror=()=>{clearTimeout(timer);no(Error("Unsupported video format"))}});
 await wait("loadeddata");add(v);
 for(let i=1;i<Math.min(120,Math.ceil(v.duration*fps));i++){const ready=wait("seeked");v.currentTime=i/fps;await ready;add(v)}
 v.removeAttribute("src");v.load()
 }else if(file.type==="image/gif"&&globalThis.ImageDecoder){
 const decoder=new ImageDecoder({type:file.type,data:await file.arrayBuffer()});
 await decoder.tracks.ready;let duration=0;
 for(let i=0;i<Math.min(120,decoder.tracks.selectedTrack.frameCount);i++){const {image}=await decoder.decode({frameIndex:i});duration+=image.duration||100000;add(image);image.close()}
 fps=Math.min(30,frames.length*1e6/duration);decoder.close()
 }else{const img=await createImageBitmap(file);add(img);img.close()}
 if(!frames.length)throw Error("No frames decoded");
 return {frames,fps,name:file.name.slice(0,60)}
 }finally{URL.revokeObjectURL(url)}
}
