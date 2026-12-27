/* Explicit local command surface bound to the exact discovered action graph. */
const fs=require('node:fs');const path=require('node:path');
const {EventJournal}=require('./event_journal.cjs');
const {parse,stringify}=require('./interfaces');
const contract=parse(fs.readFileSync(path.join(__dirname,'event_journal_contract.json'),'utf8'));
async function main(args){
  if(args[0]==='describe'){console.log(stringify({state:contract.stateShape,operations:contract.actualOriginalCommandInterfaces,requiresExplicitJournalPath:true,parallelSchedule:contract.actualOriginalParallelStateScheduling||null}));return;}
  if(args.length<4||args[0]!=='--journal')throw Error('usage: --journal PATH initialize|submit|process|snapshot SESSION [arguments]');
  const [_,file,action,session,...extra]=args;const journal=new EventJournal(file);
  try{let result;switch(action){
    case 'initialize':journal.initialize(session,parse(fs.readFileSync(0,'utf8')));result=journal.snapshot(session);break;
    case 'submit':if(extra.length!==2||!contract.actualOriginalCommandInterfaces.some(r=>r.actualCommandIdentity===extra[1]))throw Error('unknown original source operation or missing event identity');result={sequence:journal.submit(session,extra[0],{operation:extra[1],arguments:parse(fs.readFileSync(0,'utf8'))})};break;
    case 'process':result=extra[0]==='--background'?await journal.processOneAsync(session):journal.processOne(session);break;
    case 'process-independent':if(extra.length!==2||extra[0]!=='--workers')throw Error('explicit --workers WIDTH required');result=await journal.processIndependent(session,Number(extra[1]));break;
    case 'snapshot':result=journal.snapshot(session);break;
    default:throw Error('unknown local journal command');
  }console.log(stringify(result));}finally{journal.close();}
}
main(process.argv.slice(2)).catch(e=>{console.error(String(e.message||e));process.exitCode=1;});
