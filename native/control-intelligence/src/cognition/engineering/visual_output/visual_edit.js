// Revise only explicitly named relations; preserve immutable original contour vocabulary.
const CVEdit=(()=>{
 function mount(read,accept){const fs=document.createElement('fieldset'),lg=document.createElement('legend');lg.textContent='Revise the original composition';fs.append(lg);const input=document.createElement('input'),button=document.createElement('button'),undo=document.createElement('button'),status=document.createElement('p');input.id='visual-edit';input.placeholder='Place one subject to the right of another. Keep a subject fixed.';button.textContent='Apply revision';undo.textContent='Undo';button.type=undo.type='button';status.setAttribute('role','status');fs.append(input,button,undo,status);document.querySelector('article').append(fs);let prior=[],version=0;
 function refresh(r){fs.hidden=!r?.session;undo.disabled=!prior.length;button.disabled=!r?.session;}
 function reset(){version++;prior=[];refresh(null);}
 button.onclick=async()=>{const c=read(),request=input.value.trim();if(!c||!request||request.length>3000)return;const rev=++version;button.disabled=true;const stage=document.createElement('div');Object.assign(stage.style,{position:'absolute',visibility:'hidden',width:c.width+'px'});document.body.append(stage);
 try{const items=c.result.session.items,model=c.result.session.model,names=items.map(i=>i.name.toLowerCase()),clauses=request.split(/[.;\n]/).map(s=>s.trim()).filter(Boolean),locked=new Set(),edits=[];
 for(const text of clauses){const m=text.match(/^keep\s+(.+?)\s+fixed$/i);if(m){const i=names.indexOf(m[1].toLowerCase());if(i<0)throw Error('Unknown fixed subject.');locked.add(i);}else edits.push(...CVAssembly.read(text,items).constraints);}
 if(!edits.length)throw Error('No supported revision relation.');const key=(r)=>[r.x,r.y].sort().join(':')+':'+r.op,remove=model.constraints.filter(r=>edits.some(v=>key(v)===key(r))),survivors=model.constraints.filter(r=>!remove.includes(r)),affected=[...new Set(edits.flatMap(r=>[r.x,r.y]))];
 const next=await CVAssembly.compose(c.doc,stage,{width:c.width,prior:c.result.session,revision:{constraints:[...survivors,...edits],removed:remove,added:edits,survivors,locked:[...locked],affected,original:request}});if(rev!==version)return;if(!next.report.passMeasuredConstraints)throw Error('The revised relations did not all fit the measured original contours. Prior scene retained.');
 prior.push(c.result);accept(next,stage);status.textContent='Revised the named relationships while retaining the other originals.';}
 catch(e){if(rev===version)status.textContent=e.message;}finally{stage.remove();if(rev===version)refresh(read()?.result);}};
 undo.onclick=()=>{version++;if(prior.length)accept(prior.pop(),null);status.textContent='Prior composition restored.';refresh(read()?.result);};refresh(null);return{refresh,reset};
 }return{mount};
})();
