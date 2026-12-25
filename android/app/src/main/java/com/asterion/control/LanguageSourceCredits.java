package com.asterion.control;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.widget.ScrollView;
import android.widget.TextView;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
/** Attribution available on demand, not another home-screen command. */
final class LanguageSourceCredits {
    private LanguageSourceCredits(){}
    static void show(Activity a){
        String details="Japanese and English dictionary material: JMdict/EDICT Project. Copyright James William Breen and the Electronic Dictionary Research and Development Group (EDRDG). Used and adapted under Creative Commons Attribution-ShareAlike 4.0.\n\nControl preserves source identifiers, projects individual lexical witnesses and combines them with independently documented Universal Dependencies evidence. Source-derived dictionary data is CC BY-SA 4.0. This does not imply endorsement.\n\nEnglish-EWT and Japanese-GSD syntax data: Universal Dependencies contributors, CC BY-SA 4.0.";
        new AlertDialog.Builder(a).setTitle("Native language sources").setMessage(details)
            .setPositiveButton("Licence",(d,w)->read(a,"LICENSE.html","EDRDG licence"))
            .setNeutralButton("Documentation",(d,w)->read(a,"DOCUMENTATION.html","JMdict Project"))
            .setNegativeButton("Close",null).show();
    }
    private static void read(Activity a,String file,String title){
        final String official=file.equals("LICENSE.html")?"https://www.edrdg.org/edrdg/licence.html":"https://www.edrdg.org/jmdict/j_jmdict.html";
        TextView t=new TextView(a);t.setPadding(28,20,28,20);t.setTextIsSelectable(true);
        try(InputStream in=a.getAssets().open("language-sources/"+file);ByteArrayOutputStream b=new ByteArrayOutputStream()){
            byte[] buf=new byte[4096];int n;while((n=in.read(buf))!=-1){if(b.size()+n>100000)throw new java.io.IOException("Source notice too large");b.write(buf,0,n);}
            t.setText(android.text.Html.fromHtml(b.toString("ISO-8859-1")).toString());
        }catch(Exception e){t.setText("The original source is available from EDRDG.");}
        ScrollView scroll=new ScrollView(a);scroll.addView(t);
        new AlertDialog.Builder(a).setTitle(title).setView(scroll).setPositiveButton("Close",null)
           .setNeutralButton("Official source",(d,w)->{try{a.startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse(official)));}catch(android.content.ActivityNotFoundException ignored){}})
           .show();
    }
}
