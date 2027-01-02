package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.widget.ArrayAdapter;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Spinner;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Exact source-addressed cell/shape editing UI over the native observation.
 * It selects existing eligible members; the native plan and reopened package
 * establish the actual revision. No formula, rich text or arbitrary XML edit. */
final class ControlStructuredOfficeEditPanel implements AutoCloseable {
    private final Activity owner;private final JSONObject model;private final boolean workbook;private final BooleanSupplier active;private final Consumer<String> notice;private final Consumer<JSONArray> submit;private final Runnable cancel;private AlertDialog dialog;
    private final LinkedHashMap<String,JSONObject> edits=new LinkedHashMap<>();
    private boolean closed;
    ControlStructuredOfficeEditPanel(Activity owner,JSONObject model,BooleanSupplier active,Consumer<String> notice,Consumer<JSONArray> submit,Runnable cancel){this.owner=owner;this.model=model;this.workbook="spreadsheet".equals(model.opt("kind"));this.active=active;this.notice=notice;this.submit=submit;this.cancel=cancel;}
    private boolean current(){return !closed&&active.getAsBoolean();}
    private String groupKey(){return workbook?"worksheets":"slides";}
    private String memberKey(){return workbook?"cells":"shapes";}
    private String groupId(JSONObject group){return group.optString(workbook?"name":"slideId");}
    private String memberId(JSONObject row){return row.optString(workbook?"address":"shapeId");}
    private boolean editable(JSONObject row){return row!=null&&Boolean.TRUE.equals(row.opt(workbook?"isolatedScalarCellEditable":"isolatedSingleTextRunEditable"));}
    private String value(JSONObject row){Object v=row.opt(workbook?"value":"text");return v==null||JSONObject.NULL.equals(v)?"(blank)":v.toString();}
    private String key(JSONObject group,JSONObject row){return groupId(group)+"\n"+memberId(row);}
    private static String preview(String text){String line=text.replaceAll("\\R"," ");int end=Math.min(line.length(),90);if(end>0&&end<line.length()&&Character.isHighSurrogate(line.charAt(end-1)))end--;return line.substring(0,end)+(end<line.length()?"…":"");}
    void open(){groups();}
    private void groups(){
        if(!current())return;JSONArray groups=model.optJSONArray(groupKey());String[] labels=new String[groups.length()];
        for(int i=0;i<labels.length;i++){JSONObject group=groups.optJSONObject(i);labels[i]=workbook?groupId(group):"Slide "+(i+1)+" · ID "+groupId(group);}
        AlertDialog.Builder picker=new AlertDialog.Builder(owner).setTitle((workbook?"Edit original workbook cells":"Edit original slide shapes")+" · "+edits.size()+" selected")
            .setItems(labels,(d,w)->members(groups.optJSONObject(w),0)).setNegativeButton("Cancel",(d,w)->cancel.run());
        if(!edits.isEmpty())picker.setNeutralButton("Undo last",(d,w)->{String last=null;for(String k:edits.keySet())last=k;edits.remove(last);groups();}).setPositiveButton("Review edits",(d,w)->review());
        dialog=picker.create();dialog.setOnCancelListener(d->cancel.run());dialog.show();
    }
    /** Each page is only the currently visible list, not the set of editable
     * source members. All later pages and exact addresses remain reachable. */
    private void members(JSONObject group,int offset){
        if(!current())return;JSONArray rows=group.optJSONArray(memberKey());List<JSONObject> shown=new ArrayList<>();int at=offset;
        while(at<rows.length()&&shown.size()<80){JSONObject row=rows.optJSONObject(at++);if(editable(row))shown.add(row);}
        int next=at;String[] labels=shown.stream().map(row->memberId(row)+" · "+preview(value(row))+(edits.containsKey(key(group,row))?" · revised":"")).toArray(String[]::new);
        AlertDialog.Builder picker=new AlertDialog.Builder(owner).setTitle((workbook?groupId(group):"Slide ID "+groupId(group))+" · exact targets")
            .setNegativeButton("Groups",(d,w)->groups()).setPositiveButton(workbook?"Locate cell":"Locate shape",(d,w)->locate(group,offset));
        if(labels.length>0)picker.setItems(labels,(d,w)->edit(group,shown.get(w),offset));else picker.setMessage("No eligible ordinary targets on this page. Formulas, rich/field-based content and unsupported shapes are not editable here.");
        if(next<rows.length())picker.setNeutralButton("Next",(d,w)->members(group,next));
        dialog=picker.create();dialog.setOnCancelListener(d->groups());dialog.show();
    }
    private void locate(JSONObject group,int offset){
        if(!current())return;EditText id=new EditText(owner);id.setSingleLine(true);id.setHint(workbook?"Cell address (e.g. C7)":"Exact shape ID");
        AlertDialog form=new AlertDialog.Builder(owner).setTitle("Locate exact source member").setView(id).setNegativeButton("Back",(d,w)->members(group,offset)).setPositiveButton("Find",null).create();dialog=form;form.show();form.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String wanted=id.getText().toString().strip();if(workbook)wanted=wanted.toUpperCase(Locale.ROOT);JSONArray rows=group.optJSONArray(memberKey());for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(wanted.equals(memberId(row))){if(!editable(row)){id.setError("This actual source member is not eligible for isolated revision.");return;}form.dismiss();edit(group,row,offset);return;}}id.setError("No exact original member at this identity.");
        });
    }
    private static int type(Object value){if(JSONObject.NULL.equals(value))return 3;if(value instanceof Boolean)return 2;if(value instanceof Number)return 1;return 0;}
    private static Object replacement(int kind,String text)throws Exception{
        if(kind==3)return JSONObject.NULL;if(kind==0)return text;if(kind==2){if(text.equalsIgnoreCase("true"))return true;if(text.equalsIgnoreCase("false"))return false;throw new IllegalArgumentException("Enter true or false");}
        String exact=text.strip();if(!exact.matches("-?(?:0|[1-9][0-9]*)(?:\\.[0-9]+)?(?:[eE][+-]?[0-9]+)?")||exact.chars().filter(Character::isDigit).count()>15)throw new IllegalArgumentException("Enter a conventional number with no more than 15 digits, or choose exact text");
        Object parsed=new org.json.JSONTokener(exact).nextValue();if(!(parsed instanceof Number n)||!Double.isFinite(n.doubleValue()))throw new IllegalArgumentException("Enter a finite number");return parsed;
    }
    private void edit(JSONObject group,JSONObject row,int offset){
        if(!current())return;try{
            JSONObject prior=edits.get(key(group,row));LinearLayout fields=new LinearLayout(owner);fields.setOrientation(LinearLayout.VERTICAL);fields.setPadding(24,8,24,12);
            EditText input=new EditText(owner);input.setHint("Replacement");input.setMinLines(workbook?1:2);
            Spinner types=new Spinner(owner);
            if(workbook){
                types.setAdapter(new ArrayAdapter<>(owner,android.R.layout.simple_spinner_dropdown_item,new String[]{"Exact text","Number","Boolean","Blank"}));fields.addView(types);
                Object original=prior==null?row.get("value"):prior.get("replacement");types.setSelection(type(original));input.setText(JSONObject.NULL.equals(original)?"":original.toString());
            }else input.setText(prior==null?row.getString("text"):prior.getString("replacementText"));
            fields.addView(input);String title=(workbook?groupId(group)+" / "+memberId(row):"Slide "+groupId(group)+" / shape "+memberId(row));
            AlertDialog form=new AlertDialog.Builder(owner).setTitle(title).setMessage("Original: "+value(row)+(workbook?"\nUse a typed scalar. Existing formulas are not editable or recalculated; formula-like text remains text.":"\nThe original is an ordinary single text run. Geometry and other shapes remain unchanged.")).setView(fields)
                .setNegativeButton("Back",(d,w)->members(group,offset)).setPositiveButton("Keep exact edit",null).create();dialog=form;form.show();
            form.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{if(!current())return;try{
                JSONObject change=new JSONObject().put("originalPartSha256",group.getString("partSha256"));
                if(workbook){Object next=replacement(types.getSelectedItemPosition(),input.getText().toString());Object original=row.get("value");
                    if(equalValue(next,original)&&types.getSelectedItemPosition()==type(original)){edits.remove(key(group,row));form.dismiss();groups();return;}
                    change.put("sheet",groupId(group)).put("cell",memberId(row)).put("expectedKind",row.getString("kind")).put("expectedValue",original).put("replacement",next);
                }else{String next=input.getText().toString();if(next.equals(row.getString("text"))){edits.remove(key(group,row));form.dismiss();groups();return;}
                    if(next.isEmpty()||next.contains("\n")||next.contains("\r")||next.contains("\t"))throw new IllegalArgumentException("Use one nonempty text run; no new paragraph or tab");
                    change.put("slideId",groupId(group)).put("shapeId",memberId(row)).put("expectedText",row.getString("text")).put("replacementText",next);}
                if(edits.size()>=256&&!edits.containsKey(key(group,row)))throw new IllegalArgumentException("Review this native 256-edit work batch before selecting more changes");edits.put(key(group,row),change);form.dismiss();groups();
            }catch(Exception invalid){input.setError(invalid.getMessage()==null?"Invalid exact replacement":invalid.getMessage());}});
        }catch(Exception unavailable){notice.accept("Selected actual source member changed.");groups();}
    }
    private void review(){
        if(!current()||edits.isEmpty())return;JSONArray rows=new JSONArray();StringBuilder text=new StringBuilder();for(JSONObject item:edits.values()){rows.put(item);
            text.append(item.optString(workbook?"sheet":"slideId")).append(" / ").append(item.optString(workbook?"cell":"shapeId")).append(": ").append(item.opt(workbook?"expectedValue":"expectedText")).append(" → ").append(item.opt(workbook?"replacement":"replacementText")).append('\n');}
        dialog=new AlertDialog.Builder(owner).setTitle("Review exact source edits").setMessage(text+(workbook?"\nOriginal formula expressions and cached values are preserved, not recalculated; open the new workbook in its editor to recalculate if needed.":""))
            .setNegativeButton("Back",(d,w)->groups()).setPositiveButton("Prepare native revision",(d,w)->{if(current()){closed=true;submit.accept(rows);}}).create();dialog.show();
    }
    private static boolean equalValue(Object a,Object b){if(a instanceof Number&&b instanceof Number)return new java.math.BigDecimal(a.toString()).compareTo(new java.math.BigDecimal(b.toString()))==0;return java.util.Objects.equals(a,b);}
    /** Verify every native structured edit receipt against the independently
     * reviewed expected scalar or text and exact original XML member pin. */
    static void verify(JSONArray wanted,JSONObject plan,JSONObject result,boolean workbook)throws Exception{
        if(!Boolean.TRUE.equals(result.opt("allCandidatePackageMembersReopenedExact"))||!Boolean.TRUE.equals(result.opt("allUnselectedStructuredMembersPreserved"))||!Boolean.FALSE.equals(result.opt("formulaCachesRecomputed"))||!Boolean.FALSE.equals(result.opt("externalRetrievalPerformed")))throw new SecurityException("Reopened structured package evidence absent");
        JSONArray actual=result.getJSONArray("actualVerifiedStructuredEdits");if(actual.length()!=wanted.length())throw new SecurityException("Not every selected original member reopened");
        java.util.HashSet<String> seen=new java.util.HashSet<>();String group=workbook?"sheet":"slideId",member=workbook?"cell":"shapeId";
        for(int i=0;i<wanted.length();i++){JSONObject old=wanted.getJSONObject(i);boolean found=false;
            for(int j=0;j<actual.length();j++){JSONObject now=actual.getJSONObject(j);if(!old.getString(group).equals(now.opt(group))||!old.getString(member).equals(now.opt(member)))continue;
                if(!seen.add(old.getString(group)+"\n"+old.getString(member)))throw new SecurityException("Repeated reopened structured member");found=true;
                if(workbook){Object replacement=old.get("replacement");String kind=switch(type(replacement)){case 0->"text";case 1->"number";case 2->"boolean";default->"blank";};
                    if(!equalValue(old.get("expectedValue"),now.get("beforeValue"))||!old.getString("expectedKind").equals(now.opt("beforeKind"))||!equalValue(replacement,now.get("afterValue"))||!kind.equals(now.opt("afterKind"))||!Boolean.TRUE.equals(now.opt("originalStylePreserved")))throw new SecurityException("Candidate cell replacement differs from owner review");
                }else if(!old.getString("expectedText").equals(now.opt("beforeText"))||!old.getString("replacementText").equals(now.opt("afterText"))||!Boolean.TRUE.equals(now.opt("originalShapeGeometryPreserved")))throw new SecurityException("Candidate shape replacement differs from owner review");
            }if(!found)throw new SecurityException("Selected source member not reopened");
        }
        JSONArray evidence=plan.getJSONObject("body").getJSONArray("selectionEvidence"),changed=result.getJSONArray("changedParts");
        if(evidence.length()!=wanted.length())throw new SecurityException("Original selected part witnesses missing");java.util.Map<String,String> parts=new java.util.HashMap<>();
        for(int i=0;i<evidence.length();i++){JSONObject witness=evidence.getJSONObject(i);String part=witness.getString("actualOriginalPart"),pin=witness.getString("actualOriginalPartSha256");if(!pin.equals(wanted.getJSONObject(i).opt("originalPartSha256")))throw new SecurityException("Original selected part pin changed");String prior=parts.put(part,pin);if(prior!=null&&!prior.equals(pin))throw new SecurityException("Original selected part identity conflict");}
        if(parts.size()!=changed.length())throw new SecurityException("Unexpected changed package member count");for(int i=0;i<changed.length();i++){JSONObject memberRow=changed.getJSONObject(i);String required=parts.remove(memberRow.getString("part"));if(required==null||!required.equals(memberRow.opt("beforeSha256")))throw new SecurityException("Unreviewed package member changed");}
    }
    @Override public void close(){closed=true;if(dialog!=null)dialog.dismiss();dialog=null;edits.clear();}
}
