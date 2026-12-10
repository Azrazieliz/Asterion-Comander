package com.asterion.control;

import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** A single local text-picker admission. Use on the composer thread only. */
final class AssistantTextAttachment {
    static final int MAX_BYTES=16_000;
    enum Finish { STALE, DISCARDED, READY }
    static final class Ticket {
        private final Object conversation;
        private final long revision;
        private final String project;
        private Ticket(Object conversation,long revision,String project){
            this.conversation=conversation;this.revision=revision;this.project=project;
        }
        private boolean belongsTo(Object current,long currentRevision,String currentProject){
            return conversation==current&&revision==currentRevision&&project.equals(currentProject);
        }
    }
    private static final int FIRST_REQUEST=0x5000,LAST_REQUEST=0x7fff;
    private static final java.util.concurrent.atomic.AtomicInteger NEXT_REQUEST=
        new java.util.concurrent.atomic.AtomicInteger(FIRST_REQUEST);
    private Ticket pending;
    private boolean reading;
    private int requestCode;
    static int requestFloor(){return NEXT_REQUEST.get();}
    static void restoreRequestFloor(int floor){
        if(floor>=FIRST_REQUEST&&floor<=LAST_REQUEST+1)NEXT_REQUEST.accumulateAndGet(floor,Math::max);
    }
    static boolean isPickerRequest(int code){return code>=FIRST_REQUEST&&code<=LAST_REQUEST;}
    boolean pending(){return pending!=null;}
    boolean owns(Object conversation,long revision,String project){return pending!=null&&pending.belongsTo(conversation,revision,project);}
    boolean awaiting(int code){return pending!=null&&!reading&&requestCode==code;}
    int open(Object conversation,long revision,String project){
        if(pending!=null)throw new IllegalStateException("attachment_pending");
        requestCode=NEXT_REQUEST.getAndUpdate(value->value<=LAST_REQUEST?value+1:value);
        if(requestCode>LAST_REQUEST)throw new IllegalStateException("attachment_request_exhausted");
        pending=new Ticket(conversation,revision,project);reading=false;return requestCode;
    }
    Ticket selection(int code,Object conversation,long revision,String project,boolean busy){
        if(!awaiting(code))return null;
        if(busy||!pending.belongsTo(conversation,revision,project)){cancel();return null;}
        reading=true;return pending;
    }
    Finish complete(Ticket ticket,Object conversation,long revision,String project,boolean busy){
        if(ticket==null||pending!=ticket||!reading)return Finish.STALE;
        cancel();
        return !busy&&ticket.belongsTo(conversation,revision,project)?Finish.READY:Finish.DISCARDED;
    }
    void cancel(){pending=null;reading=false;}

    static String read(InputStream input)throws IOException{
        if(input==null)throw new IOException("attachment_missing_stream");
        byte[] bytes=input.readNBytes(MAX_BYTES+1);
        try{
            if(bytes.length==0||bytes.length>MAX_BYTES)throw new IOException("attachment_size");
            String result=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();
            if(result.isBlank()||result.codePoints().anyMatch(x->Character.isISOControl(x)&&x!=9&&x!=10&&x!=13))
                throw new IOException("attachment_not_text");
            return result;
        }finally{Arrays.fill(bytes,(byte)0);}
    }
}
