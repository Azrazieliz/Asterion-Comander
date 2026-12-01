package com.asterion.control;

import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Pattern;
import org.json.JSONObject;

/** Owner's current project priorities, distinct from observations of installed capabilities.
 * Routing hints never grant permissions, fabricate provider functions or retire an app.
 */
final class AssistantProjectFocus {
    private static final String NEXUS="com.asterion.nexus";
    private AssistantProjectFocus(){}
    static boolean has(String text,String pattern){
        return Pattern.compile("(?iu)(?:^|[^\\p{L}\\p{N}])(?:"+pattern+")(?:$|[^\\p{L}\\p{N}])").matcher(text).find();
    }
    static boolean nexus(JSONObject app){
        String pkg=app.optString("package");
        return pkg.equals(NEXUS)||pkg.equals(NEXUS+".acceptance");
    }
    static boolean legacy(JSONObject app){
        String name=app.optString("name");
        return !nexus(app)&&has(name,"core|rounder|downloader");
    }
    static boolean libraryIntent(String text){
        return has(text,"nexus|rounder|downloader|core|catalogue|catalog|library|libraries|bibliothèque|indexing|indexation|acquisition|download|downloading|téléchargement|terabox|asset library");
    }
    static boolean explicitLegacy(JSONObject app,String query){
        return legacy(app)&&(query.contains(app.optString("package","\u0000"))||
            (has(query,"core")&&has(app.optString("name"),"core"))||
            (has(query,"rounder")&&has(app.optString("name"),"rounder"))||
            (has(query,"downloader")&&has(app.optString("name"),"downloader")));
    }
    static int providerBonus(JSONObject app,String query,String project){
        if(!libraryIntent(query+" "+project))return 0;
        // Prefer live, approved Nexus capabilities; do not suppress a named
        // legacy app during migration, and never invoke an inferred action.
        if(nexus(app))return 40;
        if(legacy(app)&&!explicitLegacy(app,query))return -2;
        return 0;
    }
    static String context(String query,String project){
        String joined=query+" "+project;
        boolean relevant=has(joined,"asterion|nexus|rounder|downloader|elysium|model laboratory|skill studio|cycle|project|projet|repo|repository|architecture|specification|migration|reverse engineering|rétro-ingénierie");
        if(!relevant)return "";
        StringBuilder out=new StringBuilder("Owner project priorities (2026-12-01; requirements, not verified implementation): "+
            "Control is the central project-oriented intelligence, not primarily an encyclopedia or calculator. "+
            "Recover exact requirements and prior decisions; preserve existing functionality; implement, test, correct and verify real outcomes. "+
            "Prefer reusable specialist engines over redundant training; retain independent phone operation and optional self-hosted augmentation. ");
        if(libraryIntent(joined)||has(joined,"ecosystem|écosystème|migration|merge|merger|control"))
            out.append("Nexus is the successor to Core, Rounder and Downloader; their retirement is intended after functional migration, not an observed completion. Prefer live Nexus capability packs. ");
        if(has(joined,"creative|art|sound|writer|3d|créatif|ecosystem|écosystème|merge|merger"))
            out.append("Art, Sound, 3D and Writer consolidation is an open decision; preserve independent specialist engines and current functionality. ");
        if(has(joined,"reverse engineering|rétro-ingénierie|apk|binary|compatibility|interopérabilité|debug"))
            out.append("Dedicated reverse engineering for authorized application compatibility and development: static analysis, artifact identity, format understanding, diagnostics and behavioral comparison. ");
        if(has(joined,"visual|interface|diagram|chart|questionnaire|design|visualisation|ui|render"))
            out.append("Prefer useful native visual/interactive outputs with functioning controls, exact data and state restoration instead of long text-only responses. ");
        return out.toString().strip();
    }
}
