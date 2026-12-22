"""Exact long PDF page text transport; the Android PDF decoder is not emulated."""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_pdf_stream_over_old_page_and_binder_budgets(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK is required")
    root=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
    fixture=tmp_path/"PdfTextStreamHost.java"
    fixture.write_text(r"""package com.asterion.control;
import java.io.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
public final class PdfTextStreamHost {
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    interface Checked{void run()throws Exception;}
    static void rejects(Checked task)throws Exception{
        try{task.run();}catch(IllegalArgumentException|IllegalStateException|SecurityException|java.nio.charset.CharacterCodingException expected){return;}
        throw new AssertionError("Invalid partial PDF transport accepted");
    }
    public static void main(String[] args)throws Exception{
        String token="12345678-1234-1234-1234-123456789abc";
        var output=new ByteArrayOutputStream();
        var writer=new AssistantPdfTextStream.Writer(output,1,token);
        for(int p=1;p<=92;p++)writer.page(p,p==18?"":p==19?"Fictional marker:\n[PDF page 999]\nCopper remains on this page.\n":"éclair page "+p+"\n"+"x".repeat(3000)+"\n");
        var receipt=writer.finish(92);byte[] bytes=output.toByteArray();
        check(receipt.last()==92&&receipt.empty()==1&&receipt.bytes()>180000);
        check(Arrays.equals(bytes,AssistantPdfTextStream.readVerified(new ByteArrayInputStream(bytes),receipt.bytes(),receipt.sha256())));
        String text=new String(bytes,StandardCharsets.UTF_8);
        AssistantPdfTextStream.validatePages(bytes,token,1,92);
        check(text.contains("[PDF page 92 @"+token+"]")&&text.contains("[PDF page 18 @"+token+"]\n[No extractable text on this page]"));
        String source="PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: "+"a".repeat(64)+
            "\nPDF page marker token: "+token+"\nPages 1–92 of 92\n"+text;
        var markers=DocumentEvidence.pdfMarkers(source);int count=0;
        while(markers.find()){check(Integer.parseInt(markers.group(1))==++count);}
        check(count==92);
        var evidence=DocumentEvidence.select(source,"Copper",7200,3);
        check(evidence.spans.stream().anyMatch(span->span.page==19));
        check(evidence.spans.stream().noneMatch(span->span.page==999));
        rejects(()->AssistantPdfTextStream.validatePages(bytes,token,1,91));
        rejects(()->AssistantPdfTextStream.readVerified(new ByteArrayInputStream(Arrays.copyOf(bytes,bytes.length-1)),receipt.bytes(),receipt.sha256()));
        byte[] altered=bytes.clone();altered[50]^=1;
        rejects(()->AssistantPdfTextStream.readVerified(new ByteArrayInputStream(altered),receipt.bytes(),receipt.sha256()));
        rejects(()->AssistantPdfTextStream.readVerified(new ByteArrayInputStream(bytes),receipt.bytes()-1,receipt.sha256()));
        var gap=new AssistantPdfTextStream.Writer(new ByteArrayOutputStream(),70,token);
        rejects(()->gap.page(71,"skipped"));
        gap.page(70,"known");rejects(()->gap.finish(71));
        var empty=new AssistantPdfTextStream.Writer(new ByteArrayOutputStream(),1,token);
        empty.page(1," ");rejects(()->empty.finish(1));
        var invalid=new AssistantPdfTextStream.Writer(new ByteArrayOutputStream(),1,token);
        rejects(()->invalid.page(1,"\uD800"));
        var budget=new AssistantPdfTextStream.Writer(new ByteArrayOutputStream(),1,token);
        rejects(()->budget.page(1,"x".repeat(AssistantPdfTextStream.MAX_TEXT_BYTES)));
    }
}
""",encoding="utf-8")
    subprocess.run([javac,"--release","17","-d",str(tmp_path),str(root/"ProjectSourceText.java"),str(root/"AssistantPdfTextStream.java"),str(root/"DocumentEvidence.java"),str(fixture)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.PdfTextStreamHost"],check=True,timeout=10)
