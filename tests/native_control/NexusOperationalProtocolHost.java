package com.asterion.control;
import org.json.*;import java.nio.charset.StandardCharsets;import java.io.*;
public final class NexusOperationalProtocolHost{
 static final String A="a".repeat(64),B="b".repeat(64),C="c".repeat(64),D="d".repeat(64);static void require(boolean b){if(!b)throw new AssertionError();}interface Job{void run()throws Exception;}
 static void denied(Job job)throws Exception{try{job.run();throw new AssertionError("invalid scope or receipt was accepted");}catch(SecurityException expected){}}
 static JSONObject item(String id,String revision,String type,String mime,long bytes,String sha)throws Exception{return new JSONObject().put("itemId",id).put("revision",revision).put("type",type).put("mime",mime).put("bytes",bytes).put("sha256",sha);}
 static JSONObject sign(JSONObject body,java.security.KeyPair key,String domain)throws Exception{var signer=java.security.Signature.getInstance("SHA256withECDSA");signer.initSign(key.getPrivate());signer.update((domain+NexusSpecialistDelivery.canonical(body)).getBytes(StandardCharsets.UTF_8));return new JSONObject().put("body",body).put("publicKey",NexusLibraryProtocol.hex(key.getPublic().getEncoded())).put("signature",NexusLibraryProtocol.hex(signer.sign()));}
 static JSONObject catalog(JSONObject...items)throws Exception{JSONArray rows=new JSONArray();for(JSONObject item:items)rows.put(item);return new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT).put("items",rows);}
 public static void main(String[] args)throws Exception{
  byte[] text="Nexus uses memory.".getBytes(StandardCharsets.UTF_8);String sha=NexusLibraryProtocol.hash(text);JSONObject k01=item(A,B,"K01","application/x-asterion",300,C),original=item(D,C,"original","text/plain",text.length,sha).put("parentItemId",A).put("parentRevision",B);var scoped=NexusOperationalLibraryProtocol.inventory(catalog(k01,original),NexusLibraryProtocol.READ);require(scoped.size()==2&&scoped.get(D).revision.equals(C));
  denied(()->NexusOperationalLibraryProtocol.inventory(catalog(original),NexusLibraryProtocol.READ));denied(()->NexusOperationalLibraryProtocol.inventory(catalog(k01,new JSONObject(original.toString()).put("parentRevision",D)),NexusLibraryProtocol.READ));denied(()->NexusOperationalLibraryProtocol.inventory(catalog(item(A,B,"arbitrary-catalog","application/json",1,C)),NexusLibraryProtocol.READ));
  for(String profile:new String[]{"K02","K03","K04","K05","K06","E01","E02","E03","E04","E05","E06","E07","E09"}){
   JSONObject revision=item(A,B,"native."+profile,"application/x-asterion",300,C);
   require(NexusOperationalLibraryProtocol.inventory(catalog(revision),NexusOperationalLibraryProtocol.REQUEST_NATIVE).get(A).type.equals("native."+profile));
   denied(()->NexusOperationalLibraryProtocol.inventory(catalog(revision),NexusLibraryProtocol.READ));
  }
  // The actual portable-revision provider publishes only exact native
  // extents >=200 bytes; ordinary source text has its separate lower bound.
  denied(()->NexusOperationalLibraryProtocol.inventory(catalog(item(A,B,"native.K02","application/x-asterion",199,C)),NexusOperationalLibraryProtocol.REQUEST_NATIVE));
  require(NexusOperationalLibraryProtocol.inventory(catalog(item(A,B,"native.K02","application/x-asterion",200,C)),NexusOperationalLibraryProtocol.REQUEST_NATIVE).get(A).bytes==200);
  denied(()->NexusOperationalLibraryProtocol.inventory(catalog(item(A,B,"native.K07","application/x-asterion",300,C)),NexusOperationalLibraryProtocol.REQUEST_NATIVE));
  denied(()->NexusOperationalLibraryProtocol.inventory(catalog(item(A,B,"native.E01","image/png",300,C)),NexusOperationalLibraryProtocol.REQUEST_NATIVE));
  JSONObject big=item(A,B,"library.original","video/mp4",4L*1024*1024*1024,sha);
  require(NexusOperationalLibraryProtocol.inventory(catalog(big),NexusOperationalLibraryProtocol.REQUEST_ORIGINAL).get(A).bytes==4L*1024*1024*1024);
  JSONObject independent=item(A,B,"library.original","text/plain",text.length,sha);
  require(NexusOperationalLibraryProtocol.inventory(catalog(independent),NexusOperationalLibraryProtocol.REQUEST_ORIGINAL).get(A).parentId==null);
  denied(()->NexusOperationalLibraryProtocol.inventory(catalog(independent),NexusLibraryProtocol.READ));
  denied(()->NexusOperationalLibraryProtocol.inventory(catalog(k01,independent),NexusOperationalLibraryProtocol.REQUEST_ORIGINAL));
  denied(()->NexusOperationalLibraryProtocol.inventory(catalog(original),NexusOperationalLibraryProtocol.REQUEST_ORIGINAL));
  JSONObject manifest=item(A,B,"asset.receipt","application/json",300,C),media=item(D,C,"asset.E03","model/gltf-binary",400,A);require(NexusOperationalLibraryProtocol.inventory(catalog(manifest,media),NexusOperationalLibraryProtocol.REQUEST_ASSET).size()==2);denied(()->NexusOperationalLibraryProtocol.inventory(catalog(media),NexusOperationalLibraryProtocol.REQUEST_ASSET));denied(()->NexusOperationalLibraryProtocol.inventory(catalog(manifest,media,k01),NexusOperationalLibraryProtocol.REQUEST_ASSET));denied(()->NexusOperationalLibraryProtocol.inventory(catalog(manifest,media),NexusLibraryProtocol.READ));
  require(NexusOperationalLibraryProtocol.inventory(catalog(item(A,B,"E04.edit","application/json",300,C),item(D,C,"E04.mov","video/quicktime",400,A)),NexusOperationalLibraryProtocol.REQUEST_ANIMATION_RESULT).size()==2);
  ByteArrayOutputStream copy=new ByteArrayOutputStream();require(NexusVerifiedStream.copy(new ByteArrayInputStream(text),copy,text.length,sha,()->{})==text.length&&java.util.Arrays.equals(text,copy.toByteArray()));denied(()->NexusVerifiedStream.verify(new ByteArrayInputStream(text),text.length,sha,()->{throw new SecurityException("revoked");}));
  String operation="12345678-1234-4234-8234-123456789abc",namespace="87654321-4321-4321-8321-cba987654321";var q=new NexusOperationalLibraryProtocol.WriteRequest(operation,"K02",namespace,B,300,C);JSONObject receipt=new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT).put("state","committed").put("operationId",operation).put("projectId","Control").put("collectionId","nexus-control-v1-"+A).put("itemId",D).put("profile","K02").put("namespace",namespace).put("revision",B).put("sha256",C).put("bytes",300);require(q.verifyReceipt(receipt,"Control").getString("itemId").equals(D));denied(()->q.verifyReceipt(receipt,"Other"));denied(()->q.verifyReceipt(new JSONObject(receipt.toString()).put("revision",D),"Control"));denied(()->q.verifyReceipt(new JSONObject(receipt.toString()).put("state","submitted"),"Control"));denied(()->new NexusOperationalLibraryProtocol.WriteRequest(operation,"E02",namespace,B,300,C));
  // Real ECDSA signed fixture detects a mismatched exact request, byte hash and result revision.
  var kpg=java.security.KeyPairGenerator.getInstance("EC");kpg.initialize(new java.security.spec.ECGenParameterSpec("secp256r1"));var key=kpg.generateKeyPair();
  JSONObject briefBody=new JSONObject().put("schema","asterion.control.library.asset-brief/1").put("project","Fixture").put("profile","E07").put("constraints",new JSONObject().put("format","text/plain"));
  JSONObject request=sign(briefBody,key,"asterion.control.library.v1.asset.brief\n");
  JSONObject deliveryBody=new JSONObject().put("schema","asterion.control.library.asset-delivery/1").put("brief",briefBody)
      .put("issuer",NexusLibraryProtocol.hash(key.getPublic().getEncoded())).put("sha256",sha).put("bytes",text.length)
      .put("qualityAccepted",false).put("engineValidated",false).put("trainingAuthorized",false);
  String version=NexusSpecialistDelivery.digest(deliveryBody);
  var manifestItem=new NexusOperationalLibraryProtocol.Item(item(A,version,"asset.receipt","application/json",800,C));
  var mediaItem=new NexusOperationalLibraryProtocol.Item(item(D,version,"asset.E07","text/plain",text.length,sha));
  JSONObject signed=sign(deliveryBody,key,"asterion.control.library.v1.asset.receipt\n");
  require(NexusSpecialistDelivery.verify(request,signed,manifestItem,mediaItem,false).getString("sha256").equals(sha));
  denied(()->NexusSpecialistDelivery.verify(request,new JSONObject(signed.toString()).put("signature","00"),manifestItem,mediaItem,false));
  denied(()->NexusSpecialistDelivery.verify(request,signed,manifestItem,new NexusOperationalLibraryProtocol.Item(item(D,version,"asset.E07","text/plain",text.length,A)),false));
  NexusSpecialistProjectExportHost.run(request,signed,text,mediaItem);
  JSONObject animationBriefBody=new JSONObject().put("schema","asterion.control.library.e04-brief/2").put("project","Fixture");
  JSONObject animationRequest=sign(animationBriefBody,key,"asterion.control.library.v1.animation.brief\n");
  JSONObject animationBody=new JSONObject().put("schema","asterion.control.library.e04-delivery/2").put("brief",animationBriefBody)
      .put("issuer",NexusLibraryProtocol.hash(key.getPublic().getEncoded())).put("sha256",sha).put("bytes",text.length).put("plan",B).put("producer","E04").put("mime","video/quicktime")
      .put("qualityAccepted",false).put("engineValidated",false).put("trainingAuthorized",false);
  JSONObject animationSigned=sign(animationBody,key,"asterion.control.library.v1.animation.receipt\n");
  // Neutral bytes test delivery transport and signature binding, not video decoding or quality.
  NexusSpecialistProjectExportHost.run(animationRequest,animationSigned,text,new NexusOperationalLibraryProtocol.Item(item(D,B,"E04.mov","video/quicktime",text.length,sha)),true);
  System.out.println("verified actual Java Nexus v1 compatible scope/pair/parent validation, revocable exact byte stream, and exact single committed Knowledge receipt validation; provider transport fixture only");
 }
}
