package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;

/** An app selection of a verified K01 revision. This is not Character content,
 * a trust root, an executable grant, or an alternate Asterion file format. */
final class ElysiumCharacterBinding {
    static final String SCHEMA="asterion.control.character-selection/1";
    final String uri;
    final ElysiumCharacter.Selected selected;
    final boolean persistent;
    ElysiumCharacterBinding(String uri,ElysiumCharacter.Selected selected,boolean persistent){
        if(uri==null||!uri.startsWith("content://")||uri.length()>16384||selected==null
            ||!selected.revision().matches("[0-9a-f]{64}")||selected.namespace().isBlank()||selected.identity().isBlank()
            ||selected.representation().isBlank()||selected.identity().equals(selected.representation())||selected.form().isBlank()
            ||(selected.mode()!=ElysiumCharacter.PLATE&&selected.mode()!=ElysiumCharacter.MODEL)
            ||(selected.mode()&selected.candidates())==0||(selected.candidates()&~3)!=0||selected.timeline()==null
            ||selected.mode()==ElysiumCharacter.PLATE&&!selected.timeline().clips().isEmpty())throw new IllegalArgumentException("Invalid Character selection.");
        this.uri=uri;this.selected=selected;this.persistent=persistent;
    }
    JSONObject json()throws Exception{
        JSONArray clips=new JSONArray();for(ElysiumCharacter.Clip c:selected.timeline().clips())clips.put(new JSONArray().put(c.index()).put(c.start()).put(c.end()).put(c.keys()));
        return new JSONObject().put("schema",SCHEMA).put("uri",uri).put("persistent",persistent)
            .put("revision",selected.revision()).put("namespace",selected.namespace()).put("identity",selected.identity())
            .put("representation",selected.representation()).put("form",selected.form()).put("mode",selected.mode())
            .put("candidates",selected.candidates()).put("turn",Math.floorMod(selected.turn(),24)).put("clips",clips)
            .put("clip",selected.timeline().clip()).put("phase",selected.timeline().phase()).put("seconds",selected.timeline().seconds())
            .put("key",selected.timeline().key()).put("sourceTime",selected.timeline().sourceTime());
    }
    static ElysiumCharacterBinding read(JSONObject q)throws Exception{
        if(!SCHEMA.equals(q.getString("schema"))||!q.getBoolean("persistent"))throw new IllegalArgumentException("Unavailable retained Character selection.");
        JSONArray rows=q.getJSONArray("clips");if(rows.length()>1024)throw new IllegalArgumentException("Invalid retained source timeline.");
        ArrayList<ElysiumCharacter.Clip> clips=new ArrayList<>();
        for(int i=0;i<rows.length();i++){JSONArray c=rows.getJSONArray(i);if(c.length()!=4)throw new IllegalArgumentException("Invalid retained clip.");
            clips.add(new ElysiumCharacter.Clip(c.getInt(0),c.getDouble(1),c.getDouble(2),c.getInt(3)));}
        ElysiumCharacter.Timeline timeline=new ElysiumCharacter.Timeline(clips,q.getInt("clip"),q.getInt("phase"),q.getDouble("seconds"),q.getInt("key"),q.getString("sourceTime"));
        int turn=q.getInt("turn");if(turn<0||turn>=24)throw new IllegalArgumentException("Invalid retained camera.");
        return new ElysiumCharacterBinding(q.getString("uri"),new ElysiumCharacter.Selected(q.getString("revision"),q.getString("namespace"),q.getString("identity"),
            q.getString("representation"),q.getString("form"),q.getInt("mode"),q.getInt("candidates"),turn,timeline),true);
    }
    boolean same(ElysiumCharacterBinding other){return other!=null&&uri.equals(other.uri)&&selected.equals(other.selected);}
    boolean accepts(ElysiumCharacter.Frame frame){
        return frame!=null&&selected.revision().equals(frame.revision())&&selected.namespace().equals(frame.namespace())
            &&selected.identity().equals(frame.identity())&&selected.representation().equals(frame.representation())
            &&selected.form().equals(frame.form())&&selected.mode()==frame.mode()&&selected.candidates()==frame.candidates()
            &&selected.timeline().clips().equals(frame.timeline().clips());
    }
}
