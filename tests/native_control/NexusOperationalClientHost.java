package com.asterion.control;
import org.json.*;import android.content.*;import android.os.*;import java.io.*;import java.nio.charset.StandardCharsets;
public final class NexusOperationalClientHost{
 static final String A="a".repeat(64),B="b".repeat(64),C="c".repeat(64),D="d".repeat(64);
 static void require(boolean b){if(!b)throw new AssertionError();}
 interface Job{void run()throws Exception;}
 static void denied(Job job)throws Exception{try{job.run();throw new AssertionError("invalid scope accepted");}catch(SecurityException expected){}}
 static Intent consent(){return new Intent("fixture").putExtra("scope",A).putExtra("contract",NexusLibraryProtocol.CONTRACT).putExtra("authority",NexusLibraryProtocol.AUTHORITY).putExtra("expires_at_ms",System.currentTimeMillis()+60000);}
 static JSONObject nativeAsk(JSONObject request,java.util.function.BooleanSupplier stop)throws Exception{
  Process p=new ProcessBuilder(System.getProperty("control.kernel"),"--host-continuation").start();
  try(var writer=new BufferedWriter(new OutputStreamWriter(p.getOutputStream()));var reader=new BufferedReader(new InputStreamReader(p.getInputStream()))){
   JSONObject q=new JSONObject(request.toString()).put("sourceId","utterance:fixture-nexus");JSONObject grant=new JSONObject().put("memoryBytes",768L<<20).put("steps",500000).put("work",500000).put("transitions",16);
   for(int i=0;i<200;i++){if(stop.getAsBoolean())throw new InterruptedException();writer.write(q.put("grant",grant).toString());writer.newLine();writer.flush();JSONObject reply=new JSONObject(reader.readLine());if(!reply.getBoolean("ok"))throw new IllegalStateException(reply.toString());JSONObject result=reply.getJSONObject("result");if(!java.util.Set.of("suspended","in_progress").contains(result.optString("state")))return result.put("retention","volatile-history-disabled");q=new JSONObject().put("operation","cognition.interact").put("checkpoint",result.getJSONObject("checkpoint"));}
   throw new AssertionError("native source did not settle");
  }finally{p.destroy();}
 }
 public static void main(String[] args)throws Exception{
  Context app=new Context();var r=app.resolver;var stop=new CancellationSignal();
  byte[] bytes="Nexus uses memory.".getBytes(StandardCharsets.UTF_8);String sha=NexusLibraryProtocol.hash(bytes);
  var original=NexusOperationalProtocolHost.item(D,C,"original","text/plain",bytes.length,sha).put("parentItemId",A).put("parentRevision",B);
  r.scope=A;r.content=bytes;r.expectedUri="content://"+NexusLibraryProtocol.AUTHORITY+"/v1/read/"+A+"/"+D+"/"+C;
  r.receipt=NexusOperationalProtocolHost.catalog(NexusOperationalProtocolHost.item(A,B,"K01","application/x-asterion",300,C),original);
  try(var lease=NexusOperationalLibraryClient.readConsent(app).acceptRead(consent())){
   require(lease.metadata(stop).length()==2);denied(()->lease.read(D,B,stop));
   try(var exact=lease.read(D,C,stop)){require(java.util.Arrays.equals(java.nio.file.Files.readAllBytes(exact.exactFile().toPath()),bytes));require(exact.exactText(128).getJSONObject("reviewedSource").getString("text").equals("Nexus uses memory."));}
   require(r.opens==1);
   if(System.getProperty("control.kernel")!=null){JSONObject answer=NexusOperationalAcquisition.askText(lease,D,C,"What does Nexus use?",1024,stop,NexusOperationalClientHost::nativeAsk);JSONObject nativeResult=answer.getJSONObject("nativeResult");require(nativeResult.getString("answer").contains("Nexus uses memory.")&&nativeResult.getJSONObject("reviewedEvidence").getJSONArray("sourceReceipts").getJSONObject(0).getString("sourceSha256").equals(sha));require(r.opens==2);System.out.println("actual Nexus verified byte stream fed same native conditional source reasoning; exact receipt and answer verified");}
   r.refusal="REVOKED";denied(()->lease.read(D,C,stop));r.refusal=null;
  }
  // Independent ordinary source must work without fabricating a parent Character.
  r.receipt=NexusOperationalProtocolHost.catalog(NexusOperationalProtocolHost.item(D,C,"library.original","text/plain",bytes.length,sha));
  try(var independent=NexusOperationalLibraryClient.originalConsent(app).acceptRead(consent())){
   require(independent.metadata(stop).length()==1);
   try(var range=independent.openStream(D,C,stop)){
    require(new String(range.range(6,4),StandardCharsets.UTF_8).equals("uses"));
    require(new String(range.range(0,5),StandardCharsets.UTF_8).equals("Nexus"));
    require(range.verifyTo(null)==bytes.length);
   }
   try(var exact=independent.read(D,C,stop)){require(exact.exactText(128).getJSONObject("reviewedSource").getString("text").equals("Nexus uses memory."));}
   r.refusal="REVOKED";denied(()->independent.read(D,C,stop));r.refusal=null;
  }
  NexusOperationalProtocolHost.main(new String[0]);
  String operation="12345678-1234-4234-8234-123456789abc",namespace="87654321-4321-4321-8321-cba987654321";
  bytes=new byte[300];java.util.Arrays.fill(bytes,(byte)72);sha=NexusLibraryProtocol.hash(bytes);var request=new NexusOperationalLibraryProtocol.WriteRequest(operation,"K02",namespace,B,bytes.length,sha);
  r.writeReceipt=new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT).put("state","committed").put("operationId",operation).put("projectId","Control").put("collectionId","nexus-control-v1-"+A).put("itemId",D).put("profile","K02").put("namespace",namespace).put("revision",B).put("sha256",sha).put("bytes",bytes.length);
  r.writeRequest=request.json().toString();
  File file=File.createTempFile("nexus-write-", ".fixture",app.getCacheDir());
  try{java.nio.file.Files.write(file.toPath(),bytes);try(var lease=NexusOperationalLibraryClient.writeConsent(app,request,"Control").acceptWrite(consent())){
   require(lease.create(file.getCanonicalFile(),request,"Control",stop).getString("itemId").equals(D));require(r.creates==1&&r.receipts==1);
   denied(()->lease.create(file.getCanonicalFile(),request,"Control",stop));require(r.creates==1);r.writeReceipt.put("projectId","Different");denied(()->lease.receipt(stop));require(r.creates==1);
  }}finally{file.delete();}
  // Separate exact publication, interrupted after the only submitted CREATE.
  String second="12345678-1234-4234-8234-123456789abf";
  var secondRequest=new NexusOperationalLibraryProtocol.WriteRequest(second,"K02",namespace,B,bytes.length,sha);
  r.writeReceipt.put("operationId",second).put("projectId","Control");r.writeRequest=secondRequest.json().toString();
  File secondFile=File.createTempFile("nexus-write-interrupted-",".fixture",app.getCacheDir());
  try{java.nio.file.Files.write(secondFile.toPath(),bytes);r.receiptOffline=true;
    var approval=NexusOperationalLibraryClient.writeConsent(app,secondRequest,"Control");
    require(approval.intent().getExtras().getString("write_request_json").equals(secondRequest.json().toString()));
    try(var lease=approval.acceptWrite(consent())){denied(()->lease.create(secondFile.getCanonicalFile(),secondRequest,"Control",stop));}
    int creates=r.creates;require(creates==2);
    r.receiptOffline=false;String recovered=NexusOperationalLibraryClient.recoverPending(app,stop);require(recovered.contains("Nexus verified")&&r.creates==creates);
    require(NexusOperationalLibraryClient.recoverPending(app,stop).isEmpty());
  }finally{secondFile.delete();}
  // Old 32 MiB cap is not a fabricated transfer test; verify exact consent
  // carries the actual larger byte extent instead of an arbitrary ceiling.
  var large=new NexusOperationalLibraryProtocol.WriteRequest("12345678-1234-4234-8234-123456789abe","K02",namespace,B,768L*1024*1024,C);
  var exactLarge=NexusOperationalLibraryClient.writeConsent(app,large,"Control").intent().getExtras().getString("write_request_json");
  require(NexusOperationalLibraryProtocol.WriteRequest.parse(new JSONObject(exactLarge)).same(large));
  System.out.println("actual Control Nexus client: exact scope and original bytes, revoked read refused, one CREATE uncertain reply recovered only by RECEIPT, interrupted status recovery without another write, mismatched committed receipt rejected and large exact request carried; controlled provider and Android transport fixture.");
  System.exit(0);
 }
}
