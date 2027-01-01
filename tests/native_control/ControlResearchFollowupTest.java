package com.asterion.control;

/** Host original link normalization and Unicode evidence coordinates. Native
 * research and source capture behavior require the integrated paired worker. */
public final class ControlResearchFollowupTest {
    private static void equal(String a,String b){if(!a.equals(b))throw new AssertionError(a+" != "+b);}
    private static void rejected(String raw)throws Exception{try{ControlResearchFollowup.normalizedPublicLink(raw);throw new AssertionError("Invalid link accepted: "+raw);}catch(SecurityException|java.net.URISyntaxException expected){}}
    public static void main(String[] args)throws Exception{
        equal(ControlResearchFollowup.normalizedPublicLink("https://Example.org:443?q=x#part"),"https://example.org/?q=x");
        equal(ControlResearchFollowup.normalizedPublicLink("https://Example.org/a%20b/../c?x=%2F"),"https://example.org/a%20b/../c?x=%2F");
        rejected("http://example.org/a");rejected("/invented-relative");rejected("https://u@example.org/a");rejected("https://example.org:444/a");rejected("https://bad-.example.org/a");rejected("https://example.org./a");rejected("https://example.org/a\u00a0b");
        equal(ControlResearchFollowup.capturedAnchor("🙂π link λ end",3,9),"link λ");
        try{ControlResearchFollowup.capturedAnchor("🙂x",1,3);throw new AssertionError("Out-of-range anchor accepted");}catch(SecurityException expected){}
        System.out.println("Original research HTTPS link and Unicode anchor coordinates passed");
    }
}
