package com.asterion.control;

import java.security.MessageDigest;
import java.util.Arrays;
import java.util.function.BooleanSupplier;
import java.util.function.LongSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * One transient RGB observation through the existing capture authority. This
 * class neither captures sensors nor grants permission. Accessibility text is
 * deliberately absent: pixel layout measurements do not establish OCR.
 */
final class NativeObservationTransport {
    static final int MAX_PIXELS = 65536;
    static final long FRESH_MS = 2500;
    record Source(String sourceId, long generation, long capturedElapsedMs,
                  int width, int height, int nativeWidth, int nativeHeight) {}
    interface NativeCall { JSONObject call(JSONObject request) throws Exception; }
    interface TileReader { int[] read(int left,int top,int width,int height) throws Exception; }
    private NativeObservationTransport() {}

    /** Process all admitted decoded pixels through individually bounded native
     * requests. Pixel buffers are borrowed for one tile only and erased even
     * on revocation/failure. Partial coverage is explicit and grants no action. */
    static JSONObject observeTiles(Source frame,TileReader reader,BooleanSupplier current,
            LongSupplier clock,NativeCall nativeCall,long memoryBytes)throws Exception {
        if(frame==null||reader==null||frame.width()<4||frame.height()<4||frame.width()>1000000||frame.height()>1000000
                ||frame.nativeWidth()<1||frame.nativeHeight()<1||memoryBytes<=0)
            throw new IllegalArgumentException("Exact sampled frame and tile reader required");
        validateSource(frame);
        String denied=denied(frame,current,clock.getAsLong());if(denied!=null)return unavailable(denied);
        int columns=(frame.width()+255)/256,rows=(frame.height()+255)/256;
        JSONArray tiles=new JSONArray();long processed=0,required=(long)frame.width()*frame.height();String blocker="";
        long encodedBytes=0;
        outer:for(int y=0;y<rows;y++)for(int x=0;x<columns;x++) {
            denied=denied(frame,current,clock.getAsLong());if(denied!=null){blocker=denied;break outer;}
            int left=(int)((long)x*frame.width()/columns),top=(int)((long)y*frame.height()/rows);
            int width=(int)((long)(x+1)*frame.width()/columns)-left,height=(int)((long)(y+1)*frame.height()/rows)-top;
            Source source=new Source(frame.sourceId(),frame.generation(),frame.capturedElapsedMs(),width,height,frame.nativeWidth(),frame.nativeHeight());
            int[] rgb=null;JSONArray pixels=new JSONArray();JSONObject request=null;
            try {
                rgb=reader.read(left,top,width,height);
                validate(source,rgb);for(int channel:rgb){if(channel<0||channel>255)throw new IllegalArgumentException("RGB8 tile channel");pixels.put(channel);}
                long now=clock.getAsLong();denied=denied(frame,current,now);if(denied!=null){blocker=denied;break outer;}
                String pin=pixelDigest(width,height,rgb);
                JSONObject geometry=new JSONObject().put("left",left).put("top",top).put("frameWidth",frame.width()).put("frameHeight",frame.height());
                request=new JSONObject().put("operation","perception.scene.tile").put("source",encodedSource(source,now))
                    .put("tile",geometry).put("rgb",pixels).put("grant",new JSONObject().put("memoryBytes",memoryBytes));
                // Hashing and encoding can outlast the capture grant. Recheck at dispatch.
                denied=denied(frame,current,clock.getAsLong());if(denied!=null){blocker=denied;break outer;}
                JSONObject result=nativeCall.call(request);
                denied=denied(frame,current,clock.getAsLong());if(denied!=null){blocker=denied;break outer;}
                if(!matches(source,pin,now,result,"asterion.control.visual-tile/1")
                        ||!sameTile(left,top,frame.width(),frame.height(),result.optJSONObject("tile")))
                    throw new SecurityException("native_tile_source_identity_mismatch");
                if(!derivedTile(result))throw new SecurityException("native_tile_unsupported_claim");
                long estimate=(long)result.toString().length()*2;
                if(encodedBytes+estimate>memoryBytes/2){blocker="derived_scene_memory_grant";break outer;}
                encodedBytes+=estimate;tiles.put(result);processed+=(long)width*height;
            } catch(Exception|LinkageError failure) {
                blocker=failure.getMessage()!=null&&failure.getMessage().startsWith("E_")?failure.getMessage():"native_tile_unavailable";
                break outer;
            } finally {
                if(rgb!=null)Arrays.fill(rgb,0);for(int i=pixels.length()-1;i>=0;i--)pixels.remove(i);if(request!=null)request.remove("rgb");
            }
        }
        long completed=clock.getAsLong();
        denied=denied(frame,current,completed);if(denied!=null)return unavailable(denied);
        return new JSONObject().put("schema","asterion.control.multiscale-scene/1").put("source",encodedSource(frame,completed))
            .put("available",tiles.length()>0).put("complete",processed==required).put("tiles",tiles).put("processedPixels",processed)
            .put("requiredPixels",required).put("requiredTiles",(long)columns*rows).put("processedTiles",tiles.length())
            .put("blocker",blocker).put("rawPixelsRetained",false).put("actionsAuthorized",false).put("ocrAvailable",false)
            .put("authorizationRechecked",true).put("uniformBorderRequired",false)
            .put("scope","Measured local contrast shapes at multiple scales over explicit tiled frame coverage");
    }
    private static boolean sameTile(int left,int top,int frameWidth,int frameHeight,JSONObject actual)throws Exception {
        return actual!=null&&integer(actual,"left")==left&&integer(actual,"top")==top
            &&integer(actual,"frameWidth")==frameWidth&&integer(actual,"frameHeight")==frameHeight;
    }
    private static boolean derivedTile(JSONObject result) {
        if(result.has("rgb"))return false;
        for(String field:new String[]{"actionsAuthorized","actionAuthorized","ocrAvailable","rawPixelsRetained"})
            if(result.has(field)&&!Boolean.FALSE.equals(result.opt(field)))return false;
        JSONObject source=result.optJSONObject("source");
        return source!=null&&(!source.has("rawPixelsRetained")||Boolean.FALSE.equals(source.opt("rawPixelsRetained")));
    }

    static JSONObject observe(Source source, int[] rgb, BooleanSupplier current,
            LongSupplier clock, NativeCall nativeCall) throws Exception {
        return observe(source, rgb, null, current, clock, nativeCall);
    }

    static JSONObject observe(Source source, int[] rgb, JSONObject query,
            BooleanSupplier current, LongSupplier clock, NativeCall nativeCall) throws Exception {
        return observe(source, rgb, query, null, current, clock, nativeCall);
    }

    static JSONObject observe(Source source, int[] rgb, JSONObject query, JSONObject previous,
            BooleanSupplier current, LongSupplier clock, NativeCall nativeCall) throws Exception {
        validate(source, rgb);
        long start = clock.getAsLong();
        String denied = denied(source, current, start);
        if (denied != null) return unavailable(denied);
        int[] owned = rgb.clone();
        JSONArray pixels = new JSONArray();
        JSONObject request = null;
        try {
            for (int channel : owned) {
                if (channel < 0 || channel > 255) throw new IllegalArgumentException("RGB8 channel outside 0..255");
                pixels.put(channel);
            }
            String digest = pixelDigest(source.width(), source.height(), owned);
            request = new JSONObject().put("operation", "perception.layout")
                .put("source", encodedSource(source, start)).put("rgb", pixels);
            if (query != null) request.put("query", boundedQuery(query));
            if (previous != null) request.put("previous", boundedPrevious(previous));
            // Copying and hashing do not extend a frame's original freshness.
            denied = denied(source, current, clock.getAsLong());
            if (denied != null) return unavailable(denied);
            JSONObject result;
            try { result = nativeCall.call(request); }
            catch (Exception | LinkageError failed) {
                denied = denied(source, current, clock.getAsLong());
                if (denied != null) return unavailable(denied);
                JSONObject unavailable = unavailable("native_perception_unavailable")
                    .put("failure_type", failed.getClass().getSimpleName());
                String message = failed.getMessage();
                if (message != null && message.startsWith("E_"))
                    unavailable.put("failure_reason", message.substring(0, Math.min(512, message.length())));
                return unavailable;
            }
            denied = denied(source, current, clock.getAsLong());
            if (denied != null) return unavailable(denied);
            if (!matches(source, digest, start, result)) return unavailable("native_source_identity_mismatch");
            if (result.optBoolean("ocrAvailable", false)) return unavailable("unsupported_native_ocr_claim");
            // The native result is a derived observation. Never return the
            // request array, retain a raster history, or convey action authority.
            long completed = clock.getAsLong();
            denied = denied(source, current, completed);
            if (denied != null) return unavailable(denied);
            return result.put("hostTransport", new JSONObject().put("authorizationRechecked", true)
                .put("ageMs", completed - source.capturedElapsedMs())
                .put("rawPixelsRetained", false).put("actionAuthorized", false)
                .put("textSource", "none").put("pixelSource", "bounded_rgb8_raster"));
        } finally {
            Arrays.fill(owned, 0);
            // Remove every element as well as the request field: even a native
            // adapter's retained diagnostic reference cannot keep raw pixels.
            for (int i = pixels.length() - 1; i >= 0; i--) pixels.remove(i);
            if (request != null) request.remove("rgb");
        }
    }

    private static void validate(Source source, int[] rgb) {
        if (rgb == null) throw new IllegalArgumentException("Observation source and RGB required");
        validateSource(source);
        long pixels = (long) source.width() * source.height();
        if (pixels > MAX_PIXELS || rgb.length != pixels * 3)
            throw new IllegalArgumentException("Observation RGB exceeds bounded raster or has truncated pixels");
    }

    private static void validateSource(Source source) {
        if (source == null) throw new IllegalArgumentException("Observation source required");
        if (source.sourceId() == null || source.sourceId().isBlank() || source.sourceId().length() > 256)
            throw new IllegalArgumentException("Observation source identity required");
        if (source.generation() <= 0 || source.capturedElapsedMs() < 0 || source.width() < 1
                || source.height() < 1 || source.nativeWidth() < 1 || source.nativeHeight() < 1)
            throw new IllegalArgumentException("Invalid observation source extent or clock");
    }

    private static String denied(Source source, BooleanSupplier current, long now) {
        if (now < source.capturedElapsedMs() || now - source.capturedElapsedMs() >= FRESH_MS)
            return "stale_or_future_observation";
        try { if (!current.getAsBoolean()) return "observation_authority_revoked"; }
        catch (RuntimeException unavailable) { return "observation_authority_unavailable"; }
        return null;
    }

    private static JSONObject encodedSource(Source s, long now) throws Exception {
        return new JSONObject().put("sourceId", s.sourceId()).put("generation", s.generation())
            .put("capturedElapsedMs", s.capturedElapsedMs()).put("nowElapsedMs", now)
            .put("width", s.width()).put("height", s.height())
            .put("nativeWidth", s.nativeWidth()).put("nativeHeight", s.nativeHeight());
    }

    private static JSONObject boundedQuery(JSONObject input) throws Exception {
        Object raw = input.get("kind");
        if (!(raw instanceof String)) throw new IllegalArgumentException("Observation query kind must be text");
        String kind = (String) raw;
        if (!java.util.Set.of("summary", "at", "above", "below", "left", "right", "table_summary", "cell", "cell_at").contains(kind))
            throw new IllegalArgumentException("Unsupported native observation query");
        JSONObject out = new JSONObject().put("kind", kind);
        if (kind.equals("cell")) {
            long row = integer(input, "row"), column = integer(input, "column");
            if (row <= 0 || column <= 0) throw new IllegalArgumentException("Document cells use one-based row and column");
            out.put("row", row).put("column", column);
            if (input.has("tableIndex")) {
                long table = integer(input, "tableIndex");
                if (table < 0) throw new IllegalArgumentException("Document table index must be nonnegative");
                out.put("tableIndex", table);
            }
        } else if (!kind.equals("summary") && !kind.equals("table_summary")) {
            out.put("x", integer(input, "x")).put("y", integer(input, "y"));
        }
        return out;
    }

    /** Reuse only the immediately prior native descriptor, never a request or
     * an accumulated observation history. Native code verifies its geometry. */
    private static JSONObject boundedPrevious(JSONObject input) throws Exception {
        JSONArray original = input.getJSONArray("regions");
        if (original.length() > 128) throw new IllegalArgumentException("Previous observation exceeds region budget");
        JSONObject source = new JSONObject(), originalSource = input.getJSONObject("source");
        for (String key : new String[]{"sourceId", "generation", "capturedElapsedMs", "nowElapsedMs", "width", "height",
                "nativeWidth", "nativeHeight", "pixelSha256", "ageMs", "pixelDigestEncoding", "coordinateSpace", "rawPixelsRetained"})
            if (originalSource.has(key)) source.put(key, originalSource.get(key));
        JSONArray regions = new JSONArray();
        for (int i = 0; i < original.length(); i++) {
            JSONObject row = new JSONObject(), old = original.getJSONObject(i);
            for (String key : new String[]{"id", "bounds", "nativeBounds", "area", "density", "meanRgb",
                    "minimumContrast", "maximumContrast", "evidence", "semanticClass"})
                if (old.has(key)) row.put(key, old.get(key));
            regions.put(row);
        }
        JSONObject descriptor = new JSONObject().put("schema", input.getString("schema")).put("source", source).put("regions", regions);
        String encoded = descriptor.toString();
        if (encoded.length() > 131072) throw new IllegalArgumentException("Previous observation exceeds transport budget");
        return new JSONObject(encoded);
    }

    private static long integer(JSONObject value, String key) throws Exception {
        Object raw = value.get(key);
        if (!(raw instanceof Integer) && !(raw instanceof Long))
            throw new IllegalArgumentException("Observation integer field required: " + key);
        return ((Number) raw).longValue();
    }

    private static boolean matches(Source s, String digest, long requestedNow, JSONObject result) {
        return matches(s,digest,requestedNow,result,"asterion.control.pixel-layout/1");
    }
    private static boolean matches(Source s, String digest, long requestedNow, JSONObject result,String schema) {
        try {
            if (result == null) return false;
            if (!schema.equals(result.getString("schema"))) return false;
            JSONObject actual = result.getJSONObject("source");
            if (actual.has("pixelDigestEncoding") && !"sha256(le32(width)||le32(height)||row_major_rgb8)".equals(actual.getString("pixelDigestEncoding")))
                return false;
            return s.sourceId().equals(actual.getString("sourceId"))
                && s.generation() == integer(actual, "generation")
                && s.capturedElapsedMs() == integer(actual, "capturedElapsedMs")
                && requestedNow == integer(actual, "nowElapsedMs")
                && requestedNow - s.capturedElapsedMs() == integer(actual, "ageMs")
                && s.width() == integer(actual, "width") && s.height() == integer(actual, "height")
                && s.nativeWidth() == integer(actual, "nativeWidth") && s.nativeHeight() == integer(actual, "nativeHeight")
                && digest.equals(actual.getString("pixelSha256"));
        } catch (Exception malformed) { return false; }
    }

    static String pixelDigest(int width, int height, int[] rgb) throws Exception {
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        for (int extent : new int[]{width, height}) for (int shift = 0; shift < 32; shift += 8)
            digest.update((byte) (extent >>> shift));
        for (int channel : rgb) digest.update((byte) channel);
        StringBuilder hex = new StringBuilder(64);
        for (byte value : digest.digest()) hex.append(Character.forDigit((value >>> 4) & 15, 16))
            .append(Character.forDigit(value & 15, 16));
        return hex.toString();
    }

    static JSONObject unavailable(String reason) throws Exception {
        return new JSONObject().put("schema", "asterion.control.native-observation-host/1")
            .put("available", false).put("reason", reason).put("regions", new JSONArray())
            .put("relations", new JSONArray()).put("ocrAvailable", false)
            .put("rawPixelsRetained", false).put("actionAuthorized", false);
    }
}
