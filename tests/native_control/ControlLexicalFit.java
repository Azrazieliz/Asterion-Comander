package com.asterion.control;
import org.json.*;
import java.util.*;
import static com.asterion.control.NativeControlKernel.*;
/** Invented word order / co-observation fixture. No benchmark or external model. */
public final class ControlLexicalFit {
    static int checks;
    static void check(boolean yes,String label){checks++;if(!yes)throw new AssertionError(label);}
    static JSONObject o(Object... kv)throws Exception{
        JSONObject row=new JSONObject();
        for(int i=0;i<kv.length;i+=2)row.put((String)kv[i],kv[i+1]);
        return row;
    }
    static JSONArray a(Object... items){JSONArray a=new JSONArray();for(Object value:items)a.put(value);return a;}
    static JSONObject ref(String id)throws Exception{return o("kind","observed-referent","id",id);}
    static JSONObject leaf(String label,String form,String concept,int at)throws Exception{
        JSONObject features=o("language","x-synth");
        return o("id",label,"category","particle","features",features,"children",a(),
            "lexeme","token:"+form,"lemma",form,"language","x-synth","lexicalFeatures",features,
            "lexicalSpan",a(at,at+form.length()),"spans",a(a(at,at+form.length())),"meaning",ref(concept),"lexicalMeaning",ref(concept));
    }
    static JSONObject statement(String id,String left,String leftId,String verb,String right,String rightId,String part)throws Exception{
        String phrase=left+" "+verb+" "+right+".";
        int pos=left.length()+1;
        JSONObject features=o("language","x-synth");
        JSONObject frame=o("id","root","category","link","language","x-synth","features",features,
            "children",a(o("role","from","id","a"),o("role","to","id","b")),
            "lexeme","token:"+verb,"lemma",verb,"lexicalFeatures",features,"lexicalSpan",a(pos,pos+verb.length()),
            "spans",a(a(0,phrase.length())),"meaning",o("edge","s:"+verb,"left",ref(leftId),"right",ref(rightId)),
            "lexicalMeaning","s:"+verb);
        return o("id",id,"text",phrase,"sourceWork","seed:"+id,"sourceRoots",a("original:"+id),"partition",part,
            "language","x-synth","events",a(),"tree",o("root","root","nodes",a(
             leaf("a",left,leftId,0),leaf("b",right,rightId,pos+verb.length()+1),frame)));
    }
    static JSONObject model()throws Exception{
        JSONArray rows=a(statement("a","Oru","r1","nel","Foa","r2","fit"),
            statement("b","Foa","r2","zin","Iva","r3","fit"),
            statement("c","Iva","r3","pav","Oru","r1","fit"),
            statement("d","Iva","r3","nel","Oru","r1","selection"));
        JSONObject policy=o("maximumObservations",32,"minimumFitWorks",2,"minimumSelectionWorks",1,"maximumRules",64,"maximumLexemes",64,
            "costScale",1000,"minimumSelectionExactFraction",1.0,"grammarLimits",o("maximumNodes",64,"maximumStatesPerNode",512,
            "maximumCombinations",1000000,"maximumSegments",8,"maximumTextBytes",4096));
        JSONObject fit=call(o("operation","cognition.language.acquire","observations",rows,"policy",policy,"grant",grant(200000)));
        check("fitted".equals(fit.opt("state")),"synthetic grammar calibration "+fit.opt("state")+" / "+fit.opt("surfaceSelectionState"));
        return fit.getJSONObject("model");
    }
    static JSONObject grant(long work)throws Exception{return o("work",work,"memoryBytes",64L<<20,"primitiveWork",500000);}
    static JSONObject context(String id,String text,String... candidates)throws Exception{
        return o("sourceWork","scene:"+id,"sourceRoots",a("original:scene:"+id),"partition","fit","language","x-synth",
            "text",text,"referents",new JSONArray(Arrays.asList(candidates)));
    }
    static JSONObject query(JSONObject model,String form)throws Exception{
        return o("operation","cognition.language.investigate","model",model,"grant",grant(100000),
            "fitProfile","cross-situational-referents/1","language","x-synth","sourceWork","scene:A","sourceRoots",a("original:scene:A"),"text",form+" nel Foa.",
            "lexicalContexts",a(context("A",form+" nel Foa.","d29","r2","d31"),context("B","Oru zin "+form+".","r1","d50","d29")));
    }
    static JSONObject parse(JSONObject model,String text)throws Exception{
        return call(o("operation","cognition.language.parse","model",model,"text",text,"language","x-synth","grant",grant(100000)));
    }
    static void baseline(JSONObject model,String form)throws Exception{
        String novel=form+" pav Iva.";
        check("unresolved".equals(parse(model,novel).opt("state")),"unknown was already explained");
        JSONObject rows=query(model,form);
        for(int i=0;i<2;i++){
            JSONObject row=rows.getJSONArray("lexicalContexts").getJSONObject(i);
            JSONObject context=call(o("operation","cognition.language.investigate","model",model,"text",row.get("text"),
                "language",row.get("language"),"sourceWork",row.get("sourceWork"),"sourceRoots",row.get("sourceRoots"),"grant",grant(100000)));
            System.out.printf("row %d: %s (%d unresolved), complete=%s, persistentModelChanged=%s%n",i,context.opt("state"),
                context.getJSONArray("learningObjectives").length(),context.opt("completeStructuralSearch"),context.opt("persistentModelChanged"));
            check("partially-interpreted".equals(context.opt("state"))&&context.getJSONArray("learningObjectives").length()==1,
                "Context should support precisely one unresolved lexical slot");
        }
        try{JSONObject derived=call(rows);
            check(derived.optJSONObject("candidateModel")!=null&&"lexical-association-hypothesis".equals(derived.opt("state")),"No acquired model: "+derived.opt("state")+" changed="+derived.opt("persistentModelChanged")+" after source-disjoint contrasts");}
        catch(IllegalStateException ex){throw new AssertionError("Native lexical contrasts did not yield an evidence-derived association: "+ex.getMessage());}
    }
    static JSONObject row(JSONObject request,int i)throws Exception{return request.getJSONArray("lexicalContexts").getJSONObject(i);}
    static JSONObject anchor(JSONObject request)throws Exception{
        for(String k:new String[]{"sourceWork","sourceRoots","language","text"})request.put(k,row(request,0).get(k));
        return request;
    }
    static void denied(JSONObject request,String code)throws Exception{
        boolean failed=false;
        try{if(request.has("checkpoint"))callAuthenticatedContinuation(request);else call(request);}
        catch(IllegalStateException ex){failed=ex.getMessage().contains(code);}
        check(failed,"Missing expected rejection "+code);
    }
    static String formIdentity(JSONObject candidate,String form)throws Exception{
        JSONArray lexemes=candidate.getJSONObject("grammar").getJSONArray("lexemes");
        for(int i=0;i<lexemes.length();i++){
            JSONObject row=lexemes.getJSONObject(i);
            if(form.equals(row.opt("lemma")))return row.getString("id");
        }
        throw new AssertionError("Candidate did not retain the observed form");
    }
    static void tentative(JSONObject receipt,boolean found)throws Exception{
        check(!receipt.has("model")&&receipt.isNull("candidateModel")!=found&&Boolean.FALSE.equals(receipt.opt("objectiveComplete"))
            &&Boolean.FALSE.equals(receipt.opt("persistentModelChanged"))&&Boolean.FALSE.equals(receipt.opt("canonicalWrite"))
            &&Boolean.FALSE.equals(receipt.opt("independentGroundingEstablished"))&&Boolean.TRUE.equals(receipt.opt("requiresIndependentEvidence"))
            &&Boolean.FALSE.equals(receipt.opt("worldFactsAsserted"))&&Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))
            &&Boolean.FALSE.equals(receipt.opt("selectionUsedToFit"))&&Boolean.FALSE.equals(receipt.opt("generalLanguageQualified")),
            "Fit observations may support a hypothesis, never independent grounding or activation");
    }
    static void demonstrate(JSONObject model,String form,JSONObject fit)throws Exception{
        tentative(fit,true);
        JSONObject candidate=fit.getJSONObject("candidateModel");
        String identity=formIdentity(candidate,form);
        check(identity.startsWith("observed:")&&!identity.contains("scene:"),"Identity must not depend on investigation handles");
        check(!candidate.getString("revision").equals(model.getString("revision"))
            &&model.getString("revision").equals(fit.getString("predecessorRevision")),"Predecessor model revision lost");
        check(candidate.getJSONObject("grammar").getJSONArray("lexemes").length()==model.getJSONObject("grammar").getJSONArray("lexemes").length()+1
            &&candidate.getJSONObject("grammar").getJSONArray("rules").toString().equals(model.getJSONObject("grammar").getJSONArray("rules").toString()),
            "Lexical investigation changed grammar or produced extra identities");
        check(fit.getJSONArray("coObservedCandidates").length()==1&&"d29".equals(fit.getJSONArray("coObservedCandidates").get(0)),"Intersection was not unique");
        for(String evidence:new String[]{"scene:A","original:scene:B"}){
            JSONObject retracted=call(o("operation","cognition.language.retract","model",candidate,"removeSources",a(evidence)));
            check(Boolean.TRUE.equals(retracted.opt("invalidated"))&&retracted.isNull("model"),"Retracted evidence left a lexical hypothesis");
        }
        String novel=form+" pav Iva.";
        JSONObject response=parse(candidate,novel);
        check("understood".equals(response.opt("state"))&&Boolean.TRUE.equals(response.opt("completeSearch")),"Novel composition not derivable under explicit candidate");
        JSONObject interpretation=response.getJSONArray("interpretations").getJSONObject(0);
        JSONObject verified=call(o("operation","cognition.language.verify_tree","model",candidate,"tree",interpretation.getJSONObject("tree")));
        JSONObject meaning=verified.getJSONObject("meaning");
        check("s:pav".equals(meaning.opt("edge"))&&"d29".equals(meaning.getJSONObject("left").opt("id"))
            &&"co-observation-hypothesis".equals(meaning.getJSONObject("left").opt("kind"))&&"r3".equals(meaning.getJSONObject("right").opt("id"))
            &&Boolean.FALSE.equals(verified.opt("worldFactVerified")),"Derived meaning lost its uncertainty or used the wrong referent");
        check("unresolved".equals(parse(model,novel).opt("state")),"Original model mutated by candidate use");
        JSONObject other=query(model,form);
        row(other,0).put("sourceWork","elsewhere:1").put("sourceRoots",a("other-record:1")).put("referents",a("r2","d29","u9"));
        row(other,1).put("sourceWork","elsewhere:2").put("sourceRoots",a("other-record:2")).put("referents",a("u4","r1","d29"));
        JSONObject alt=call(anchor(other)).getJSONObject("candidateModel");
        check(identity.equals(formIdentity(alt,form))&&!candidate.getString("revision").equals(alt.getString("revision")),
            "Equivalent form was tied to the source ID or evidence revision was lost");
        JSONObject reverse=query(model,form);
        JSONArray rows=reverse.getJSONArray("lexicalContexts");
        reverse.put("lexicalContexts",a(rows.get(1),rows.get(0)));
        check(candidate.get("revision").equals(call(anchor(reverse)).getJSONObject("candidateModel").get("revision")),
            "Order of context presentation changed the candidate revision");
    }
    static void adverse(JSONObject model,String form)throws Exception{
        JSONObject q=query(model,form);
        row(q,1).put("referents",a("d31","r1","d29"));
        JSONObject ambiguous=call(q);tentative(ambiguous,false);
        check("ambiguous-lexical-association".equals(ambiguous.opt("state"))&&"[\"d29\",\"d31\"]".equals(ambiguous.getJSONArray("coObservedCandidates").toString()),
            "An indeterminate alternative was forced to one referent");
        q=query(model,form);row(q,1).put("referents",a("r1","d80"));
        JSONObject contradiction=call(q);tentative(contradiction,false);
        check("conflicting-lexical-observations".equals(contradiction.opt("state"))&&contradiction.getJSONArray("coObservedCandidates").length()==0,
            "Disjoint candidate sets produced an association");
        q=query(model,form);row(q,1).put("text",form+" nel Foa.");
        JSONObject duplicate=call(q);tentative(duplicate,false);
        check("insufficient-lexical-contrast".equals(duplicate.opt("state")),"Repeated literal context counted as an independent contrast");
        q=query(model,form);row(q,1).put("text","Oru zin Lumé.");
        JSONObject different=call(q);tentative(different,false);
        check("insufficient-lexical-contrast".equals(different.opt("state")),"Different unknown forms were conflated");
        q=query(model,form);row(q,1).put("text","Oru zin Foa.");
        JSONObject known=call(q);tentative(known,false);
        check("insufficient-lexical-contrast".equals(known.opt("state")),"Context without a lexical gap installed a candidate");
        q=query(model,form);row(q,1).put("sourceRoots",a("original:scene:A"));denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);row(q,1).put("sourceWork","scene:A");denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);row(q,1).put("sourceWork","seed:a");denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);row(q,1).put("sourceWork","seed:d");denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);row(q,1).put("partition","selection");denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);row(q,1).put("meaning",ref("d29"));denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);row(q,1).put("referents",a("d29","d29"));denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);row(q,1).put("referents",a("d29",o("label","d50")));denied(q,"E_LANGUAGE_EVIDENCE");
        q=query(model,form);q.put("text","other anchor");denied(q,"E_LANGUAGE_EVIDENCE");
    }
    static void resume(JSONObject model,String form,JSONObject serial)throws Exception{
        JSONObject q=query(model,form);q.put("grant",grant(3).put("memoryBytes",1));
        JSONObject receipt=call(q);
        check("suspended".equals(receipt.opt("state"))&&"memory".equals(receipt.opt("blocker"))&&receipt.getJSONObject("progress").getLong("grantWork")==0,
            "Insufficient physical memory was not resumable");
        JSONObject cp=receipt.getJSONObject("checkpoint");
        boolean seenPartial=false,secondContext=false,changed=false;
        long previous=0;int cursor=0,restarts=0;
        while("suspended".equals(receipt.opt("state"))){
            tentative(receipt,false);
            if(++restarts>256)throw new AssertionError("Synthetic host harness failed to observe progress");
            q=query(model,form);q.put("grant",grant(3)).put("checkpoint",new JSONObject(cp.toString()));
            receipt=callAuthenticatedContinuation(q);
            JSONObject progress=receipt.getJSONObject("progress");
            long used=progress.getLong("grantWork"),total=progress.getLong("totalWork");
            int next=progress.getInt("fitCursor");
            check(total==previous+used&&used>0&&used<=3&&next>=cursor,"Unexpected restart, stagnation or overspend");
            previous=total;cursor=next;
            if("suspended".equals(receipt.opt("state"))){
                cp=receipt.getJSONObject("checkpoint");JSONObject state=cp.getJSONObject("state");
                if(!state.isNull("context")){
                    seenPartial=true;if(next==1)secondContext=true;
                    if(!changed){
                        JSONObject shift=query(model,form).put("checkpoint",new JSONObject(cp.toString()));
                        row(shift,1).put("referents",a("r1","d99","d29"));denied(shift,"E_LANGUAGE_CHECKPOINT");
                        changed=true;
                    }
                }
            }
        }
        tentative(receipt,true);
        check(seenPartial&&secondContext&&changed&&cursor==2&&receipt.isNull("checkpoint"),"Did not retain exact inner parse and outer evidence cursor");
        check(receipt.getJSONObject("candidateModel").get("revision").equals(serial.getJSONObject("candidateModel").get("revision"))
            &&previous==serial.getJSONObject("progress").getLong("totalWork"),"Resumed computation differs from uninterrupted fit");
        System.out.printf("LEXICAL_CURSOR_PROOF work=%d smallGrants=%d contrasts=%d%n",previous,restarts,cursor);
    }
    public static void main(String[] args)throws Exception{
        check(available(),"Native library not available");
        JSONObject model=model();String form="Züli";
        baseline(model,form);
        JSONObject fit=call(query(model,form));demonstrate(model,form,fit);
        adverse(model,form);resume(model,form,fit);
        System.out.println("CONTROL_LEXICAL_FIT_PASS checks="+checks+" syntheticOnly=true independentGrounding=false device=false");
    }
}
