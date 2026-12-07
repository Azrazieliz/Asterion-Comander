package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import org.json.JSONArray;
import org.json.JSONObject;

/** Real Android parser, actual bytes beyond former 4 KiB cap and false receipt rejection. */
final class TransferBatchReceiptProbe {
    private static void require(boolean value,String label){
        if(!value)throw new AssertionError(label);
    }
    interface Checked{void run()throws Exception;}
    private static void reject(Checked action)throws Exception{
        try{action.run();throw new AssertionError("Invalid receipt accepted");}
        catch(Exception expected){}
    }
    static void run()throws Exception{
        String digest="a".repeat(64),parent="f".repeat(32);
        JSONArray files=new JSONArray();
        long total=0;
        for(int i=0;i<64;i++){
            String id=String.format(java.util.Locale.ROOT,"%032x",i+1);
            String name="fixture-"+i+".bin";
            long bytes=i==0?0:100000L+i;total+=bytes;
            JSONObject result=new JSONObject().put("name",name).put("size",bytes).put("sha256",digest)
                .put("verified",true).put("location","Downloads/Asterion Control/"+name)
                .put("android_uri","content://media/"+(i+1));
            files.put(new JSONObject().put("id",id).put("name",name).put("state","completed")
                .put("size",bytes).put("bytes_sent",bytes).put("verified",true)
                .put("sha256",digest).put("result",result));
        }
        JSONObject job=new JSONObject().put("id",parent).put("kind","batch").put("direction","pc_to_phone")
            .put("state","completed").put("worker_active",false).put("files_total",64).put("files_verified",64)
            .put("size",total).put("bytes_sent",total).put("children",files);
        byte[] raw=job.toString().getBytes(StandardCharsets.UTF_8);
        require(raw.length>4000&&raw.length<TransferReceiptCodec.MAX_RESPONSE,"large bounded receipt fixture");
        JSONObject parsed=TransferReceiptCodec.read(new ByteArrayInputStream(raw));
        require(TransferReceiptCodec.summarizeBatch(parsed).startsWith("64 / 64 files verified"),"exact decoded batch");
        parsed.put("files_verified",63);
        reject(()->TransferReceiptCodec.summarizeBatch(parsed));
        parsed.put("files_verified",64);
        JSONObject child=parsed.getJSONArray("children").getJSONObject(1);
        child.getJSONObject("result").put("sha256","b".repeat(64));
        reject(()->TransferReceiptCodec.summarizeBatch(parsed));
        child.getJSONObject("result").put("sha256",digest);
        child.put("size","100001");
        reject(()->TransferReceiptCodec.summarizeBatch(parsed));
        child.put("size",100001L);
        child.put("id",parsed.getJSONArray("children").getJSONObject(0).getString("id"));
        reject(()->TransferReceiptCodec.summarizeBatch(parsed));
        reject(()->TransferReceiptCodec.read(new ByteArrayInputStream(new byte[TransferReceiptCodec.MAX_RESPONSE+1])));
        reject(()->TransferReceiptCodec.read(new ByteArrayInputStream(new byte[]{(byte)0xc3,(byte)0x28})));
    }
}
