package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

public final class AssistantTextAttachmentTest {
    private static int assertions;
    private static void require(boolean passed,String check){assertions++;if(!passed)throw new AssertionError(check);}
    private static String read(byte[] data)throws IOException{return AssistantTextAttachment.read(new ByteArrayInputStream(data));}
    private static void rejected(byte[] data)throws Exception{
        try{read(data);}catch(IOException expected){assertions++;return;}
        throw new AssertionError("accepted invalid attachment");
    }
    public static void main(String[] args)throws Exception{
        Object original=new Object(),other=new Object();
        AssistantTextAttachment attachment=new AssistantTextAttachment();
        int first=attachment.open(original,3,"Project 1");
        require(attachment.selection(first,other,3,"Project 1",false)==null,"cannot read after switching conversations");
        require(!attachment.pending(),"obsolete picker no longer blocks draft");
        int second=attachment.open(original,3,"Project 1");
        require(first!=second&&AssistantTextAttachment.isPickerRequest(second),"unique Android request identity");
        require(attachment.selection(first,original,3,"Project 1",false)==null&&attachment.awaiting(second),"stale picker cannot consume replacement");
        require(attachment.complete(null,original,3,"Project 1",false)==AssistantTextAttachment.Finish.STALE,"no read token cannot deliver data");
        var ticket=attachment.selection(second,original,3,"Project 1",false);
        require(ticket!=null&&attachment.pending(),"exact selection admitted");
        require(attachment.selection(second,original,3,"Project 1",false)==null,"duplicate picker result does not dispatch a second read");
        require(attachment.complete(ticket,other,3,"Project 1",false)==AssistantTextAttachment.Finish.DISCARDED,"async success cannot append to another conversation");
        require(attachment.complete(ticket,original,3,"Project 1",false)==AssistantTextAttachment.Finish.STALE,"switching back does not revive retired result");
        int third=attachment.open(original,3,"Project 1");
        var pending=attachment.selection(third,original,3,"Project 1",false);
        attachment.cancel();
        int fourth=attachment.open(original,3,"Project 1");
        require(attachment.complete(pending,original,3,"Project 1",false)==AssistantTextAttachment.Finish.STALE&&attachment.awaiting(fourth),"cancelled read cannot retire newer selection or alter draft");
        var chosen=attachment.selection(fourth,original,3,"Project 1",false);
        require(attachment.complete(chosen,original,4,"Project 1",false)==AssistantTextAttachment.Finish.DISCARDED,"same conversation after new turn is not the original draft");
        int fifth=attachment.open(original,4,"Project 1");
        chosen=attachment.selection(fifth,original,4,"Project 1",false);
        require(attachment.complete(chosen,original,4,"Project 2",false)==AssistantTextAttachment.Finish.DISCARDED,"project change must not disclose draft attachment");
        int sixth=attachment.open(original,5,"Project 2");
        chosen=attachment.selection(sixth,original,5,"Project 2",false);
        require(attachment.complete(chosen,original,5,"Project 2",true)==AssistantTextAttachment.Finish.DISCARDED,"busy composer does not accept asynchronous write");
        int seventh=attachment.open(original,6,"Project 2");
        chosen=attachment.selection(seventh,original,6,"Project 2",false);
        require(attachment.complete(chosen,original,6,"Project 2",false)==AssistantTextAttachment.Finish.READY,"preserve successful readback in exact draft");
        require(attachment.complete(chosen,original,6,"Project 2",false)==AssistantTextAttachment.Finish.STALE,"success consumed exactly once");
        var recreated=new AssistantTextAttachment();
        int restoredFloor=AssistantTextAttachment.requestFloor()+8;
        AssistantTextAttachment.restoreRequestFloor(restoredFloor);
        int next=recreated.open(original,6,"Project 2");
        require(next==restoredFloor&&recreated.selection(seventh,original,6,"Project 2",false)==null,
            "recreated activity cannot consume retained older result");
        String originalText="\tRésumé — 日本語\r\n";
        require(read(originalText.getBytes(StandardCharsets.UTF_8)).equals(originalText),"multilingual source bytes preserved");
        require(read("x".repeat(AssistantTextAttachment.MAX_BYTES).getBytes(StandardCharsets.UTF_8)).length()==AssistantTextAttachment.MAX_BYTES,"exact byte size limit");
        rejected(new byte[0]);rejected(new byte[]{(byte)0x80});rejected(new byte[]{'a',0});
        rejected("x".repeat(AssistantTextAttachment.MAX_BYTES+1).getBytes(StandardCharsets.UTF_8));
        System.out.println("AssistantTextAttachment: "+assertions+" assertions passed");
    }
}
