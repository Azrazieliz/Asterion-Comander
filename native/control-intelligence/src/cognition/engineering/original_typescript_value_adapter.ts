// Adapt the exact original finite JSON TypeScript declaration to the
// synthesized native computation. No domain behavior is implemented here.
function sourceValue(value: unknown): V {
  if(value===null||typeof value==="boolean"||typeof value==="string"||typeof value==="bigint")return value;
  if(typeof value==="number"){if(!Number.isFinite(value))throw new TypeError("original nonfinite value");return value;}
  if(Array.isArray(value))return value.map(sourceValue);
  if(typeof value==="object"){const result:{[key:string]:V}={};for(const [key,item] of Object.entries(value)){if(key==="__proto__")throw new TypeError("original value prototype field");result[key]=sourceValue(item);}return result;}
  throw new TypeError("original JSON-compatible input required");
}
function originalValue(value: V): unknown {
  if(typeof value==="bigint"){const n=Number(value);if(!Number.isSafeInteger(n)||BigInt(n)!==value)throw new TypeError("original ECMAScript exact integer conversion");return n;}
  if(Array.isArray(value))return value.map(originalValue);
  if(value!==null&&typeof value==="object"){return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,originalValue(v)]));}
  return value;
}
function originalShape(shape:any,value:unknown):boolean{
 switch(shape.kind){
 case "any":return true;
 case "null":return value===null;
 case "boolean":return typeof value==="boolean";
 case "string":return typeof value==="string";
 case "number":return typeof value==="number"&&Number.isFinite(value);
 case "integer":return typeof value==="number"&&Number.isSafeInteger(value)&&(shape.minimum===undefined||value>=shape.minimum)&&(shape.maximum===undefined||value<=shape.maximum);
 case "unsignedInteger":return typeof value==="number"&&Number.isSafeInteger(value)&&value>=0&&(shape.maximum===undefined||value<=shape.maximum);
 case "array":return Array.isArray(value)&&(shape.length===undefined||value.length===shape.length)&&value.every(v=>originalShape(shape.items,v));
 case "record":{if(value===null||typeof value!=="object"||Array.isArray(value))return false;const record=value as Record<string,unknown>,fields=shape.fields as Record<string,any>;return Object.entries(fields).every(([k,s])=>Object.prototype.hasOwnProperty.call(record,k)?originalShape(s,record[k]):Array.isArray(shape.optionalFields)&&shape.optionalFields.includes(k))&&(shape.additional===true||Object.keys(record).every(k=>Object.prototype.hasOwnProperty.call(fields,k)));}
 case "union":return Array.isArray(shape.options)&&shape.options.some((s:any)=>originalShape(s,value));
 default:return false;
 }
}
export function runOriginalTyped(input:unknown):unknown{
 const result=originalValue(solve(sourceValue(input)));
 if(!originalShape(exactOriginalOutputShape,result))throw new TypeError("synthesized result violates original declared return type");
 return result;
}
