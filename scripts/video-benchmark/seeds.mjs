export default function createSeedCodec(){
  const ascii=s=>Uint8Array.from(s,c=>c.charCodeAt(0));
  const join=parts=>{const out=new Uint8Array(parts.reduce((n,p)=>n+p.length,0));let at=0;for(const p of parts){out.set(p,at);at+=p.length;}return out;};
  const specs=[
    {name:"landscape-motion",width:128,height:72,fps:30,frames:60,pattern:"motion"},
    {name:"portrait-wrapper",width:128,height:72,fps:30,frames:60,pattern:"wrapper"},
    {name:"portrait-native",width:72,height:128,fps:30,frames:60,pattern:"motion"},
    {name:"letterbox",width:128,height:72,fps:30,frames:60,pattern:"letterbox"}
  ];
  function pixel(s,n,x,y){
    if(s.pattern==="letterbox"&&(y<12||y>=s.height-12))return[16,128,128];
    if(s.pattern==="wrapper"&&(x<44||x>=84))return[40+Math.floor(y/12)*3,154,116];
    const bx=(n*2)%(s.width-20),by=14+(Math.floor(n/4)%(Math.max(1,s.height-36)));
    if(x>=bx&&x<bx+20&&y>=by&&y<by+18)return[210,80,190];
    return[32+((x*2+y+n*3)%176),96+Math.floor(x*64/s.width),150+Math.floor(y*48/s.height)];
  }
  function frame(s,n){
    const yBytes=s.width*s.height,cw=s.width/2,ch=s.height/2;
    const out=new Uint8Array(yBytes*3/2);
    for(let y=0;y<s.height;y++)for(let x=0;x<s.width;x++)out[y*s.width+x]=pixel(s,n,x,y)[0];
    for(let y=0;y<ch;y++)for(let x=0;x<cw;x++){const p=pixel(s,n,x*2+1,y*2+1);out[yBytes+y*cw+x]=p[1];out[yBytes+yBytes/4+y*cw+x]=p[2];}
    return out;
  }
  function video(s){
    if(!Number.isInteger(s.width)||!Number.isInteger(s.height)||s.width<2||s.height<2||s.width%2||s.height%2||s.width>4096||s.height>2160||!Number.isInteger(s.frames)||s.frames<1||s.frames>1800||!Number.isInteger(s.fps)||s.fps<1||s.fps>120)throw Error("unsupported seed dimensions/time");
    const h=ascii(`YUV4MPEG2 W${s.width} H${s.height} F${s.fps}:1 Ip A1:1 C420jpeg XCOLORRANGE=LIMITED\n`);
    const marker=ascii("FRAME\n");const parts=[h];for(let n=0;n<s.frames;n++)parts.push(marker,frame(s,n));return join(parts);
  }
  function inspectVideo(data){
    const end=data.indexOf(10);if(end<0||end>1024)throw Error("seed header missing");
    const header=String.fromCharCode(...data.subarray(0,end));const m=/^YUV4MPEG2 W(\d+) H(\d+) F(\d+):1 Ip A1:1 C420jpeg XCOLORRANGE=LIMITED$/.exec(header);
    if(!m)throw Error("unsupported seed header");
    const [width,height,fps]=m.slice(1).map(Number);
    if(width<2||height<2||width%2||height%2||width>4096||height>2160||fps<1||fps>120)throw Error("seed bounds");
    const size=width*height*3/2;let at=end+1,count=0;
    while(at<data.length){if(count>=1800||at+6+size>data.length)throw Error("truncated/excess seed frame");for(let i=0;i<6;i++)if(data[at+i]!==[70,82,65,77,69,10][i])throw Error("seed frame delimiter changed");at+=6+size;count++;}
    if(!count)throw Error("empty seed");
    return{format:"yuv4mpeg2",width,height,fps,frames:count,duration_seconds:count/fps,frame_bytes:size};
  }
  function audio(seconds=2){
    const rate=48000,channels=2,samples=seconds*rate;
    if(!Number.isInteger(samples)||samples<1||samples>rate*30)throw Error("seed audio duration");
    const out=new Uint8Array(44+samples*channels*2);const v=new DataView(out.buffer);
    out.set(ascii("RIFF"),0);v.setUint32(4,out.length-8,true);out.set(ascii("WAVEfmt "),8);v.setUint32(16,16,true);v.setUint16(20,1,true);v.setUint16(22,channels,true);v.setUint32(24,rate,true);v.setUint32(28,rate*channels*2,true);v.setUint16(32,channels*2,true);v.setUint16(34,16,true);out.set(ascii("data"),36);v.setUint32(40,out.length-44,true);
    for(let n=0;n<samples;n++)for(let c=0;c<channels;c++){const phase=(n*440+c*12000)%48000;const val=phase<12000?Math.trunc(phase*4096/12000):phase<36000?4096-Math.trunc((phase-12000)*4096/12000):-4096+Math.trunc((phase-36000)*4096/12000);v.setInt16(44+(n*channels+c)*2,val,true);}
    return out;
  }
  function inspectAudio(data){
    if(data.length<44)throw Error("short WAV seed");const v=new DataView(data.buffer,data.byteOffset,data.byteLength),t=(a,n)=>String.fromCharCode(...data.subarray(a,a+n));
    if(t(0,4)!=="RIFF"||t(8,8)!=="WAVEfmt "||t(36,4)!=="data"||v.getUint32(4,true)!==data.length-8||v.getUint32(16,true)!==16||v.getUint16(20,true)!==1||v.getUint16(22,true)!==2||v.getUint32(24,true)!==48000||v.getUint32(28,true)!==192000||v.getUint16(32,true)!==4||v.getUint16(34,true)!==16||v.getUint32(40,true)!==data.length-44||(data.length-44)%4)throw Error("WAV seed shape changed");
    return{format:"wav_pcm_s16le",channels:2,sample_rate:48000,samples:(data.length-44)/4,duration_seconds:(data.length-44)/4/48000};
  }
  return{specs,video,frame,audio,inspectVideo,inspectAudio};
}
