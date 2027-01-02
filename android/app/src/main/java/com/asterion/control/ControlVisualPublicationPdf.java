package com.asterion.control;

/** Fixed host PDF container for the actual composed SVG publication pages.
 * Installed only after the existing exact native editorial-renderer admission.
 * No external printing, Java bridge, source fetching or new composition. */
final class ControlVisualPublicationPdf {
    private ControlVisualPublicationPdf(){}
    // Standalone byte codec, also exercised independently of WebView. Images
    // are actual canvas-produced JPEGs, not invented or selectable PDF text.
    static String codec(){return """
        const CVLocalRasterPdf=(()=>{
            const enc=new TextEncoder(),ascii=s=>enc.encode(s);
            function encode(pages,budget,sourcePin){
                if(!Array.isArray(pages)||!pages.length||!Number.isSafeInteger(budget)||budget<1||!/^[a-f0-9]{64}$/.test(sourcePin))throw Error('Missing exact local PDF source or budget.');
                const parts=[],offsets=[0];let size=0;
                function put(data){const bytes=typeof data==='string'?ascii(data):data;if(!bytes||!Number.isSafeInteger(bytes.byteLength)||bytes.byteLength<1||size+bytes.byteLength>budget||size+bytes.byteLength>=10000000000)throw Error('Complete PDF exceeds the available local output budget.');parts.push(bytes);size+=bytes.byteLength;}
                const obj=(id,body)=>{if(id!==offsets.length)throw Error('PDF object order changed.');offsets.push(size);put(id+' 0 obj\\n');for(const part of body)put(part);put('\\nendobj\\n');};
                const dimension=n=>{if(!Number.isFinite(n)||n<=0)throw Error('Actual page geometry unavailable.');return String(Math.round(n*1000)/1000);};
                put('%PDF-1.4\\n');put(new Uint8Array([37,226,227,207,211,10]));
                const kids=pages.map((_,i)=>(4+3*i)+' 0 R').join(' ');
                obj(1,['<< /Type /Catalog /Pages 2 0 R >>']);
                obj(2,['<< /Type /Pages /Count '+pages.length+' /Kids [ '+kids+' ] >>']);
                obj(3,['<< /Producer (Asterion Control local raster publication) /Subject (Original verified visual source SHA-256: '+sourcePin+') >>']);
                for(let i=0;i<pages.length;i++){
                    const p=pages[i],jpeg=p.jpeg,w=dimension(p.pageWidth),h=dimension(p.pageHeight),id=4+3*i;
                    if(!Number.isSafeInteger(p.width)||p.width<1||!Number.isSafeInteger(p.height)||p.height<1||!(jpeg instanceof Uint8Array)||jpeg.length<4||jpeg[0]!==255||jpeg[1]!==216||jpeg[jpeg.length-2]!==255||jpeg[jpeg.length-1]!==217)throw Error('Actual JPEG page raster unavailable.');
                    obj(id,['<< /Type /Page /Parent 2 0 R /MediaBox [0 0 '+w+' '+h+'] /Resources << /XObject << /Im0 '+(id+1)+' 0 R >> >> /Contents '+(id+2)+' 0 R >>']);
                    obj(id+1,['<< /Type /XObject /Subtype /Image /Width '+p.width+' /Height '+p.height+' /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length '+jpeg.length+' >>\\nstream\\n',jpeg,'\\nendstream']);
                    const commands='q\\n'+w+' 0 0 '+h+' 0 0 cm\\n/Im0 Do\\nQ\\n';
                    obj(id+2,['<< /Length '+ascii(commands).length+' >>\\nstream\\n'+commands+'endstream']);
                }
                const xref=size,table=['xref\\n0 '+offsets.length+'\\n0000000000 65535 f \\n'];
                for(let i=1;i<offsets.length;i++)table.push(String(offsets[i]).padStart(10,'0')+' 00000 n \\n');
                put(table.join(''));put('trailer\\n<< /Size '+offsets.length+' /Root 1 0 R /Info 3 0 R >>\\nstartxref\\n'+xref+'\\n%%EOF\\n');
                return new Blob(parts,{type:'application/pdf'});
            }
            return Object.freeze({encode});
        })();
        """;}
    static String hook(String sourceSha){
        if(sourceSha==null||!sourceSha.matches("[a-f0-9]{64}"))throw new SecurityException("Exact visual source SHA-256 required");
        return "(()=>{"+codec()+"""
            const sourcePin='__PIN__';let busy=false,ownerClick=false;
            document.addEventListener('click',event=>{
                const target=event.target?.closest?.('button');
                if(event.isTrusted&&target?.textContent==='Print / save PDF'&&!target.disabled){ownerClick=true;setTimeout(()=>ownerClick=false,0);}
            },true);
            window.print=async()=>{
                if(!ownerClick||busy)return;ownerClick=false;
                const host=document.getElementById('art'),note=document.getElementById('note'),stage=window.__controlLocalVisual;
                if(!host||!note||!stage)return;busy=true;
                try{
                    // Snapshot every real page of the selected current edition,
                    // not just the visible slide or sampled painted review.
                    const original=[...host.children].filter(x=>x.namespaceURI==='http://www.w3.org/2000/svg'&&x.localName==='svg');
                    if(!original.length)throw Error('Wait for the actual publication pages.');
                    const budget=stage.remaining();if(!Number.isSafeInteger(budget)||budget<1)throw Error('No local output memory remains.');
                    let sourceUnits=0;
                    const pages=original.map(svg=>{
                        const v=svg.viewBox.baseVal;
                        if(![v.width,v.height].every(n=>Number.isFinite(n)&&n>0))throw Error('Actual publication page geometry unavailable.');
                        const clone=svg.cloneNode(true);clone.style.removeProperty('display');clone.style.removeProperty('margin-bottom');
                        clone.setAttribute('xmlns','http://www.w3.org/2000/svg');clone.setAttribute('width',String(v.width));clone.setAttribute('height',String(v.height));
                        const source=new XMLSerializer().serializeToString(clone);sourceUnits+=source.length;
                        if(sourceUnits*2>budget*2)throw Error('Current edition source exceeds the available local snapshot memory.');
                        return{source,pageWidth:v.width*.75,pageHeight:v.height*.75,sourceWidth:v.width,sourceHeight:v.height};
                    });
                    let bytes=0;const actual=[];
                    for(let i=0;i<pages.length;i++){
                        if(!stage.remaining())throw Error('Local output budget unavailable.');
                        note.textContent='Painting PDF page '+(i+1)+' of '+pages.length+' locally…';
                        const p=pages[i],scale=Math.min(1,Math.sqrt(budget/(2*p.sourceWidth*p.sourceHeight))),
                            width=Math.max(1,Math.round(p.sourceWidth*scale)),height=Math.max(1,Math.round(p.sourceHeight*scale));
                        if(!Number.isSafeInteger(width)||!Number.isSafeInteger(height)||width*height*8>budget*4)throw Error('Actual page raster exceeds the current local memory allowance.');
                        const url=URL.createObjectURL(new Blob([p.source],{type:'image/svg+xml;charset=utf-8'}));
                        let canvas=null;try{
                            const image=new Image();image.src=url;await image.decode();
                            canvas=document.createElement('canvas');canvas.width=width;canvas.height=height;
                            const context=canvas.getContext('2d');if(!context)throw Error('Actual local page paint unavailable.');
                            context.fillStyle='#fff';context.fillRect(0,0,width,height);context.drawImage(image,0,0,width,height);
                            const blob=await new Promise(resolve=>canvas.toBlob(resolve,'image/jpeg',.97));
                            if(!blob||blob.type!=='image/jpeg'||blob.size+bytes>budget)throw Error('Complete PDF exceeds the available local output budget.');
                            const jpeg=new Uint8Array(await blob.arrayBuffer());bytes+=jpeg.length;actual.push({width,height,pageWidth:p.pageWidth,pageHeight:p.pageHeight,jpeg});
                        }finally{URL.revokeObjectURL(url);if(canvas){canvas.width=1;canvas.height=1;}}
                    }
                    const pdf=CVLocalRasterPdf.encode(actual,stage.remaining(),sourcePin);
                    const before=stage.manifest().files.length,url=URL.createObjectURL(pdf);
                    try{const a=document.createElement('a');a.href=url;a.download='control-publication.pdf';a.click();}
                    finally{URL.revokeObjectURL(url);}
                    const output=stage.manifest().files;
                    if(output.length!==before+1||output[before].filename!=='control-publication.pdf'||output[before].bytes!==pdf.size)throw Error('PDF could not be staged within the local output budget.');
                    note.textContent='All '+pages.length+' current-edition pages staged as raster PDF. Text is not selectable; editable SVG/JSON remain available. Choose Save local output below; no printer or file has been used yet.';
                }catch(error){note.textContent=String(error?.message||'Local PDF export unavailable.');}
                finally{busy=false;}
            };
            return true;
        })()
        """.replace("__PIN__",sourceSha);
    }
}
