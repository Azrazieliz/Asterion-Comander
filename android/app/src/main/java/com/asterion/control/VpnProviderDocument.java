package com.asterion.control;

import android.content.ContentResolver;
import android.content.Intent;
import android.net.Uri;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** Private, one-time Android document picker. The config never leaves device. */
final class VpnProviderDocument {
    private static final int MAX_BYTES=16_000;
    private VpnProviderDocument(){}
    static Intent picker(){
        Intent request=new Intent(Intent.ACTION_OPEN_DOCUMENT);
        request.addCategory(Intent.CATEGORY_OPENABLE);
        // Android file providers do not agree on the MIME type for .conf.
        request.setType("*/*");
        return request.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
    }
    static String read(ContentResolver documents,Uri file)throws Exception{
        if(file==null||!"content".equals(file.getScheme()))throw new IOException("Expected an Android document");
        byte[] bytes=new byte[MAX_BYTES+1];
        try(InputStream input=documents.openInputStream(file)){
            if(input==null)throw new IOException("Document unavailable");
            int used=0;
            while(used<bytes.length){
                int n=input.read(bytes,used,bytes.length-used);
                if(n<0)break;
                if(n==0)throw new IOException("Document cannot be read");
                used+=n;
            }
            if(used<1||used>MAX_BYTES)throw new IOException("Invalid WireGuard document length");
            int start=used>=3&&bytes[0]==(byte)0xef&&bytes[1]==(byte)0xbb&&bytes[2]==(byte)0xbf?3:0;
            String value=StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(bytes,start,used-start)).toString();
            if(value.codePoints().anyMatch(c->Character.isISOControl(c)&&c!='\r'&&c!='\n'&&c!='\t'))
                throw new IOException("Invalid WireGuard document text");
            return value;
        }finally{Arrays.fill(bytes,(byte)0);}
    }
}
