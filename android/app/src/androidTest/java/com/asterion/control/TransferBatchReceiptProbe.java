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
    private static void singleFileProof()throws Exception{
        String id="a".repeat(32),sha="b".repeat(64),name="sample (1).bin";
        JSONObject file=new JSONObject().put("name",name).put("size",0).put("verified",true)
            .put("location","Downloads/Asterion Control/"+name).put("sha256",sha);
        JSONObject job=new JSONObject().put("id",id).put("state","completed").put("worker_active",false)
            .put("size",0).put("bytes_sent",0).put("sha256",sha).put("android_name","sample.bin").put("result",file);
        for(String uri:new String[]{"content://downloads/857","content://media/1","content://media/external/downloads/42",
                                   "content://media/external_primary/downloads/42","content://media/AB12-3F45/downloads/257"}){
            file.put("android_uri",uri);
            require(TransferReceiptCodec.single(job,id,"pc_to_phone").publication==file,"legacy collision-renamed download");
        }
        require(TransferReceiptCodec.single(job,id,"phone_to_pc")==null,"retained direction conflict");
        require(TransferReceiptCodec.single(job,"e".repeat(32),"")==null,"retained ID conflict");
        for(String uri:new String[]{"content://","content://media/external/images/44","content://media/9223372036854775808"}){
            file.put("android_uri",uri);
            require(TransferReceiptCodec.single(job,id,"")==null,"not a Downloads row");
        }
        file.put("android_uri","content://media/1");
        file.put("verified","true");
        require(TransferReceiptCodec.single(job,id,"")==null,"string verification");
        file.put("verified",true);
        for(Object invalid:new Object[]{JSONObject.NULL,false,"0",0.5,-1,Long.MAX_VALUE}){
            job.put("bytes_sent",invalid);
            require(TransferReceiptCodec.single(job,id,"")==null,"coerced counter");
        }
        job.remove("bytes_sent");
        require(TransferReceiptCodec.single(job,id,"")==null,"missing counter on empty file");
        job.put("size",5).put("bytes_sent",4).put("pc_name",name).put("direction","phone_to_pc");
        file.remove("android_uri");file.remove("location");
        file.put("size",5).put("direction","phone_to_pc");
        require(TransferReceiptCodec.single(job,id,"")==null,"partial completion");
        job.put("bytes_sent",5);
        require(TransferReceiptCodec.single(job,id,"phone_to_pc").publication==file,"Windows receipt");
        file.put("name","other.bin");
        require(TransferReceiptCodec.single(job,id,"")==null,"wrong Windows destination");
        file.put("name",name).put("sha256","c".repeat(64));
        require(TransferReceiptCodec.single(job,id,"")==null,"conflicting result hash");
        file.put("sha256",sha);
        job.put("expected_export_sha256","c".repeat(64));
        require(TransferReceiptCodec.single(job,id,"")==null,"admitted digest changed");
        job.put("state","outcome_unknown").put("bytes_sent",3).put("result",JSONObject.NULL).put("export_id","1".repeat(32));
        require(!TransferReceiptCodec.single(job,id,"").recoveryBound,"wrong digest supports recovery");
        job.put("expected_export_sha256",sha);
        require(TransferReceiptCodec.single(job,id,"").recoveryBound,"retained Windows identity");
        job.remove("export_id");
        require(!TransferReceiptCodec.single(job,id,"").recoveryBound,"missing Windows identity");
        job.put("direction","pc_to_phone").put("phone_transfer_id","legacy-identifier");
        require(TransferReceiptCodec.single(job,id,"").recoveryBound,"retained Android identity");
        job.put("cancellation_requested",true);
        require(!TransferReceiptCodec.single(job,id,"").recoveryBound,"cancellation suggests resume");
    }
    private static void progressBinding()throws Exception{
        String id="a".repeat(32),sha="b".repeat(64);
        JSONObject progress=new JSONObject().put("id",id).put("state","transferring").put("worker_active",true)
            .put("size",500).put("bytes_sent",40).put("sha256",sha);
        require(sha.equals(TransferReceiptCodec.single(progress,id,"").digest),"progress digest");
        progress.put("expected_sha256","c".repeat(64));
        require(TransferReceiptCodec.single(progress,id,"")==null,"contradictory admitted digest");
        progress.remove("expected_sha256");
        progress.put("sha256","wrong");
        require(TransferReceiptCodec.single(progress,id,"")==null,"malformed progress digest");
        progress.remove("sha256");
        require(TransferReceiptCodec.single(progress,id,"").digest==null,"legacy progress without digest");
    }
    static void run()throws Exception{
        singleFileProof();
        progressBinding();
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
        TransferReceiptCodec.Batch snapshot=TransferReceiptCodec.batch(parsed);
        require(snapshot.members().size()==64,"all admitted child IDs captured");
        reject(()->snapshot.members().clear());
        JSONObject first=parsed.getJSONArray("children").getJSONObject(0);
        first.getJSONObject("result").put("name","fixture-0 (1).bin")
            .put("location","Downloads/Asterion Control/fixture-0 (1).bin");
        require(snapshot.members().equals(TransferReceiptCodec.batch(parsed).members()),"publication rename changed admission");
        first.put("name","other.bin");
        require(!snapshot.members().equals(TransferReceiptCodec.batch(parsed).members()),"changed admission went unnoticed");
        first.put("name","fixture-0.bin");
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
        child.getJSONObject("result").put("android_uri","content://media/external/images/2");
        reject(()->TransferReceiptCodec.summarizeBatch(parsed));
        child.getJSONObject("result").put("android_uri","content://media/2");
        child.put("id",parent);
        reject(()->TransferReceiptCodec.summarizeBatch(parsed));
        child.put("id",parsed.getJSONArray("children").getJSONObject(0).getString("id"));
        reject(()->TransferReceiptCodec.summarizeBatch(parsed));
        reject(()->TransferReceiptCodec.read(new ByteArrayInputStream(new byte[TransferReceiptCodec.MAX_RESPONSE+1])));
        reject(()->TransferReceiptCodec.read(new ByteArrayInputStream(new byte[]{(byte)0xc3,(byte)0x28})));
    }
}
