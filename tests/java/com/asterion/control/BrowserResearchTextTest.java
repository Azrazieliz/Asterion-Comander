package com.asterion.control;
public final class BrowserResearchTextTest {
    public static void main(String[] args)throws Exception{
        String source=BrowserResearchText.capture("https://example.test/a","Fixture","A rare Orchid appears.",1000);
        if(!source.contains(BrowserResearchText.sha("A rare Orchid appears.")))throw new AssertionError("digest");
        if(!BrowserResearchText.excerpt(source,"orchid").contains("Orchid"))throw new AssertionError("match");
        if(!BrowserResearchText.excerpt(source,"Fixture").startsWith("No literal match"))throw new AssertionError("metadata is not source content");
        if(!BrowserResearchText.excerpt(source,"notpresent").startsWith("No literal match"))throw new AssertionError("missing");
        if(!BrowserResearchText.excerpt("a.b literal","a.b").contains("a.b"))throw new AssertionError("literal regex");
        String raw="x".repeat(BrowserResearchText.LIMIT-1)+"\uD83C";
        String truncated=BrowserResearchText.capture("https://example.test/a","Fixture",raw,BrowserResearchText.LIMIT+1L,1000);
        int start=BrowserResearchText.validateCapture(truncated);
        if(truncated.length()-start!=BrowserResearchText.LIMIT-1||!truncated.contains("truncated prefix"))throw new AssertionError("Exact truncated coverage");
        String complete=BrowserResearchText.capture("https://example.test/a","Fixture","Full text",9L,1000);
        if(!complete.contains("complete observed text")||BrowserResearchText.validateCapture(complete)<=0)throw new AssertionError("Complete visible text coverage");
        for(String bad:new String[]{complete.replace("Visible text SHA-256: ","Visible text SHA-256: 0"),complete.replace("retained 9 of 9","retained 9 of 10")}){
            try{BrowserResearchText.validateCapture(bad);throw new AssertionError("Invalid metadata accepted");}catch(IllegalArgumentException expected){}
        }
        try{BrowserResearchText.capture("https://example.test/a","Fixture","Too short",24L,1000);throw new AssertionError("Invalid DOM extent accepted");}catch(IllegalArgumentException expected){}
        if(BrowserResearchText.validateCapture(source)<=0)throw new AssertionError("Legacy source capture lost");

        System.out.println("Browser source capture and comparison passed");
    }
}
