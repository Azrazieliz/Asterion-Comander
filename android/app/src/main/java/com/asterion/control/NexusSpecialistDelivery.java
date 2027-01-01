package com.asterion.control;

import android.os.CancellationSignal;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.KeyFactory;
import java.security.Signature;
import java.security.spec.X509EncodedKeySpec;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Map;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONObject;

/** A specialist consent is not a production or quality receipt. Open both
 * pinned files and independently verify the signed manifest's exact brief,
 * result hash, size and slot revision before consumers can inspect the pair. */
final class NexusSpecialistDelivery implements AutoCloseable {
    final NexusOperationalLibraryClient.VerifiedSource manifest,media;
    final JSONObject body;
    private NexusSpecialistDelivery(NexusOperationalLibraryClient.VerifiedSource m,NexusOperationalLibraryClient.VerifiedSource o,JSONObject b){manifest=m;media=o;body=b;}
    static String canonical(Object v)throws Exception{
        if(v==null||v==JSONObject.NULL)return "null";
        if(v instanceof JSONObject j){ArrayList<String> keys=new ArrayList<>();j.keys().forEachRemaining(keys::add);Collections.sort(keys);ArrayList<String> out=new ArrayList<>();for(String key:keys)out.add(JSONObject.quote(key)+":"+canonical(j.get(key)));return "{"+String.join(",",out)+"}";}
        if(v instanceof JSONArray a){ArrayList<String> out=new ArrayList<>();for(int i=0;i<a.length();i++)out.add(canonical(a.get(i)));return "["+String.join(",",out)+"]";}
        if(v instanceof String s)return JSONObject.quote(s);
        if(v instanceof Number n)return JSONObject.numberToString(n);
        if(v instanceof Boolean b)return b.toString();throw new SecurityException("Unsupported signed value");
    }
    static String digest(JSONObject value)throws Exception{return NexusLibraryProtocol.hash(canonical(value).getBytes(StandardCharsets.UTF_8));}
    private static byte[] unhex(String value,int maximum){NexusLibraryProtocol.require(value.matches("[0-9a-f]+")&&value.length()%2==0&&value.length()<=maximum,"Invalid signed delivery key");byte[] b=new byte[value.length()/2];for(int i=0;i<b.length;i++)b[i]=(byte)Integer.parseInt(value.substring(i*2,i*2+2),16);return b;}
    static String verifiedSigner(JSONObject envelope,String domain)throws Exception{
        NexusLibraryProtocol.keys(envelope,"body","publicKey","signature");byte[] raw=unhex(envelope.getString("publicKey"),256);
        var key=KeyFactory.getInstance("EC").generatePublic(new X509EncodedKeySpec(raw));
        NexusLibraryProtocol.require(key instanceof java.security.interfaces.ECPublicKey,"Expected P-256 project key");
        var ec=(java.security.interfaces.ECPublicKey)key;var params=java.security.AlgorithmParameters.getInstance("EC");params.init(new java.security.spec.ECGenParameterSpec("secp256r1"));var expected=params.getParameterSpec(java.security.spec.ECParameterSpec.class);
        NexusLibraryProtocol.require(java.util.Arrays.equals(raw,ec.getEncoded())&&ec.getParams().getOrder().equals(expected.getOrder())&&ec.getParams().getCurve().equals(expected.getCurve())&&ec.getParams().getGenerator().equals(expected.getGenerator())&&ec.getParams().getCofactor()==expected.getCofactor(),"Expected canonical P-256 project key");
        var verifier=Signature.getInstance("SHA256withECDSA");verifier.initVerify(key);verifier.update((domain+canonical(envelope.getJSONObject("body"))).getBytes(StandardCharsets.UTF_8));
        try{NexusLibraryProtocol.require(verifier.verify(unhex(envelope.getString("signature"),160)),"Invalid exact project signature");}catch(java.security.SignatureException malformed){throw new SecurityException("Invalid exact project signature",malformed);}
        return NexusLibraryProtocol.hash(raw);
    }
    static JSONObject verify(JSONObject requested,JSONObject delivered,NexusOperationalLibraryProtocol.Item metadata,NexusOperationalLibraryProtocol.Item output,boolean animation)throws Exception{
        String domain=animation?"animation":"asset";
        String issuer=verifiedSigner(requested,"asterion.control.library.v1."+domain+".brief\n");
        verifiedSigner(delivered,"asterion.control.library.v1."+domain+".receipt\n");
        JSONObject body=delivered.getJSONObject("body"),brief=requested.getJSONObject("body");
        String schema=body.getString("schema");
        NexusLibraryProtocol.require((animation?(schema.equals("asterion.control.library.e04-delivery/1")||schema.equals("asterion.control.library.e04-delivery/2")):schema.equals("asterion.control.library.asset-delivery/1"))&&
            canonical(brief).equals(canonical(body.getJSONObject("brief")))&&issuer.equals(body.get("issuer"))&&metadata.revision.equals(output.revision)&&
            output.sha.equals(body.get("sha256"))&&output.bytes==NexusLibraryProtocol.integer(body,"bytes")&&
            Boolean.FALSE.equals(body.get("qualityAccepted"))&&Boolean.FALSE.equals(body.get("engineValidated"))&&Boolean.FALSE.equals(body.get("trainingAuthorized")),"Signed delivery does not match the authorized exact brief and media");
        if(animation)NexusLibraryProtocol.require("E04.edit".equals(metadata.type)&&"E04".equals(body.opt("producer"))&&Set.of("E04.mov","E04.apng").contains(output.type),"Wrong animation result profile");
        else{
            String profile=brief.getString("profile");boolean motion="E04".equals(profile)&&"model/gltf-binary".equals(brief.getJSONObject("constraints").opt("format"));
            NexusLibraryProtocol.require("asset.receipt".equals(metadata.type)&&output.type.equals(motion?"asset.E04.motion":"asset."+profile),"Wrong specialist result profile");
        }
        NexusLibraryProtocol.require(animation?(metadata.revision.equals(body.optString("plan"))&&output.mime.equals(body.optString("mime"))):metadata.revision.equals(digest(body)),"Exact result revision changed");
        return body;
    }
    static NexusSpecialistDelivery read(NexusOperationalLibraryClient.ReadLease scope,JSONObject brief,CancellationSignal stop)throws Exception{
        Map<String,NexusOperationalLibraryProtocol.Item> items=scope.list(stop);
        boolean animation=NexusOperationalLibraryProtocol.REQUEST_ANIMATION_RESULT.equals(scope.mode);
        String metadataType=animation?"E04.edit":"asset.receipt";
        NexusOperationalLibraryProtocol.Item info=items.values().stream().filter(i->i.type.equals(metadataType)).findFirst().orElseThrow(),data=items.values().stream().filter(i->!i.type.equals(metadataType)).findFirst().orElseThrow();
        NexusOperationalLibraryClient.VerifiedSource manifest=null,media=null;
        try{
            // Verify the exact signed brief and advertised media before
            // staging even one byte of the specialist result.
            NexusLibraryProtocol.require(info.bytes<=Math.max(1,(Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory()))/8),"Signed receipt exceeds current metadata working extent");
            manifest=scope.read(info.id,info.revision,stop);
            JSONObject signed=new JSONObject(Files.readString(manifest.exactFile().toPath(),StandardCharsets.UTF_8));
            JSONObject body=verify(brief,signed,info,data,animation);scope.requireCurrent(stop);
            media=scope.read(data.id,data.revision,stop);scope.requireCurrent(stop);
            NexusSpecialistDelivery pair=new NexusSpecialistDelivery(manifest,media,body);manifest=null;media=null;return pair;
        }finally{if(manifest!=null)manifest.close();if(media!=null)media.close();}
    }
    @Override public void close(){media.close();manifest.close();}
}
