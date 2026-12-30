// Preserve native integer values outside JavaScript's safe numeric range.
// The typed editors already send integer arguments as exact decimal strings.
function parseExactSourceJson(text){
 let out='',i=0;const numberPattern=/-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/y;
 while(i<text.length){
  if(text[i]==='"'){
   const start=i++;while(i<text.length){if(text[i]==='\\'){i+=2;continue;}if(text[i++]==='"')break;}
   out+=text.slice(start,i);continue;
  }
  if(text[i]==='-'||/[0-9]/.test(text[i])){
   numberPattern.lastIndex=i;const match=numberPattern.exec(text);
   if(match){const token=match[0];i+=token.length;
    if(!/[.eE]/.test(token)){const value=BigInt(token);if(value>9007199254740991n||value< -9007199254740991n){out+=JSON.stringify(token);continue;}}
    out+=token;continue;
   }
  }
  out+=text[i++];
 }
 return JSON.parse(out);
}
const $=s=>document.querySelector(s), el=(tag,text)=>{const n=document.createElement(tag);if(text!==undefined)n.textContent=text;return n};
const label=s=>String(s).replaceAll('_',' ').replace(/([a-z])([A-Z])/g,'$1 $2');
let sourceControlOrdinal=0;
function field(spec,name,initial=undefined){
  const k=spec.kind, box=el('div'), title=el('label',label(name)), identity='source-control-'+(++sourceControlOrdinal);box.className='typed-source-control';box.append(title);
  if(k==='record'){const f=el('fieldset');f.append(el('legend',label(name)));title.hidden=true;box.append(f);const optional=new Set(spec.optionalFields||[]),children=Object.entries(spec.fields).map(([key,s])=>{const c=field(s,key,initial&&typeof initial==='object'?initial[key]:undefined),wrapper=el('div');let include=null;if(optional.has(key)){const l=el('label','Include '+label(key)),group=el('fieldset');include=el('input');include.type='checkbox';l.prepend(include);group.append(c.node);include.checked=initial!==undefined&&initial!==null&&Object.hasOwn(initial,key);group.hidden=!include.checked;group.disabled=!include.checked;wrapper.append(l,group);include.onchange=()=>{group.hidden=!include.checked;group.disabled=!include.checked;};}else wrapper.append(c.node);f.append(wrapper);return {key,c,include};});let extras=null;if(spec.additional){const l=el('label','Additional fields (JSON object)');extras=el('textarea');extras.value='{}';l.append(extras);f.append(l);}return {node:box,value:()=>({fields:Object.fromEntries(children.filter(r=>!r.include||r.include.checked).map(r=>[r.key,r.c.value()])),...(extras?{additional:extras.value}:{})})};}
  if(k==='union'){const select=el('select'),area=el('fieldset');const choices=spec.options.map((s,i)=>{const o=el('option',label(s.kind)+' '+(i+1));o.value=String(i);select.append(o);return s;});select.id=identity;title.htmlFor=identity;let child;const change=()=>{child=field(choices[Number(select.value)],name);area.replaceChildren(child.node);};select.onchange=change;box.append(select,area);change();return {node:box,value:()=>({branch:Number(select.value),value:child.value()})};}
  if(k==='array'){const rows=[],area=el('fieldset'),add=el('button','Add '+label(name));add.type='button';box.append(area);const fixed=spec.length!==undefined;if(!fixed)box.append(add);const insert=(start=undefined)=>{const child=field(spec.items,name+' item',start),line=el('div'),remove=el('button','Remove');remove.type='button';line.append(child.node);if(!fixed)line.append(remove);const entry={child,line};rows.push(entry);area.append(line);remove.onclick=()=>{const i=rows.indexOf(entry);if(i>=0)rows.splice(i,1);line.remove();}};add.onclick=()=>insert();const existing=Array.isArray(initial)?initial:[];for(let i=0;i<(fixed?spec.length:existing.length);i++)insert(existing[i]);return {node:box,value:()=>rows.map(r=>r.child.value())};}
  const input=el(k==='any'?'textarea':'input');input.id=identity;title.htmlFor=identity;if(k==='boolean'){input.type='checkbox';}else if(k==='integer'||k==='unsignedInteger'){input.type='text';input.inputMode='numeric';input.pattern=k==='integer'?'-?[0-9]+':'[0-9]+';input.required=true;}else if(k==='number'){input.type='text';input.inputMode='decimal';input.required=true;}else if(k==='null'){input.value='null';input.readOnly=true;}else if(k==='any'){input.value='null';}else input.type='text';title.append(input);
  if(initial!==undefined&&initial!==null){if(k==='boolean')input.checked=initial===true;else if(k==='any')input.value=JSON.stringify(initial);else if(k!=='null')input.value=String(initial);}return {node:box,value:()=>k==='boolean'?input.checked:k==='null'?null:input.value};
}
