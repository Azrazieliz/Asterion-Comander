package com.asterion.control;

import org.json.JSONObject;

/** Run with compiled Control classes and an Android framework host jar.
 * No service is started; only the real notice selector consumes each receipt. */
public final class ElysiumObservationReceiptTest {
    private static int cases;

    private static void test(String json,boolean captured) throws Exception {
        JSONObject receipt=json==null?null:new JSONObject(json);
        String message=ElysiumOverlayService.observationMessage(receipt);
        if(captured!=message.startsWith("Screen sampled without saving")||
                (!captured&&!message.startsWith("Screen observation unavailable"))||
                message.contains("PRIVATE_CONTENT"))throw new AssertionError(json+": "+message);
        cases++;
    }

    public static void main(String[] args) throws Exception {
        test(null,false);
        test("{}",false);
        test("{\"ok\":true}",false);
        test("{\"pixels\":{\"available\":true}}",false);
        test("{\"ok\":false,\"pixels\":{\"available\":true},\"error\":\"PRIVATE_CONTENT\"}",false);
        test("{\"ok\":true,\"pixels\":{\"available\":false},\"accessibility\":{\"available\":true}}",false);
        test("{\"ok\":true,\"pixels\":{}}",false);
        test("{\"ok\":true,\"pixels\":null}",false);
        test("{\"ok\":true,\"pixels\":{\"available\":true},\"text_regions\":[\"PRIVATE_CONTENT\"]}",true);
        System.out.println(cases+" transient-screen toast cases passed");
    }
}
