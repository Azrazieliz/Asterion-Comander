package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
public final class ControlCognitivePresentationHarness {
    private static void require(boolean condition,String message){if(!condition)throw new AssertionError(message);}
    private static void exactPreviews(JSONObject unique)throws Exception{
        String ratio="9".repeat(1210)+"/2";
        JSONObject large=new JSONObject(unique.toString()).put("particular",new JSONArray().put("31/7").put(ratio));
        JSONObject envelope=new JSONObject().put("ok",true).put("result",large);
        String before=envelope.toString(),full=ControlCognitivePresentation.render(envelope);
        require(full.contains("current = "+ratio)&&full.contains("independently recomputed"),"Full rational or proof lost");
        String preview=ControlCognitivePresentation.render(envelope,1200);
        require(preview.length()<=1200&&preview.contains("voltage = 31/7")&&!preview.contains("current =")&&
            preview.contains("complete evidence"),"A short preview can cut the denominator off an exact value");
        require(ControlCognitivePresentation.render(envelope,full.length()).equals(full),"Exact fit was shortened");
        require(before.equals(envelope.toString()),"Rendering changed the original evidence");
        JSONObject family=new JSONObject(unique.toString()).put("status","underdetermined")
            .put("particular",new JSONArray().put("31/7").put("0"))
            .put("nullspace",new JSONArray().put(new JSONArray().put(ratio).put("1")));
        String direction=ControlCognitivePresentation.render(family,256);
        require(direction.length()<=256&&!direction.contains("Direction 1:")&&direction.contains("complete evidence"),
            "A partial solution direction was exposed");
    }
    private static void linearColumnIdentity()throws Exception{
        // The equation form and solver both accept "x x" for two independent columns.
        JSONObject result=new JSONObject().put("schema","asterion.control.exact-linear-result/1")
            .put("status","unique").put("names",new JSONArray().put("x").put("x"))
            .put("particular",new JSONArray().put("-1/3").put("2/3"));
        JSONObject wrapped=new JSONObject().put("ok",true).put("result",result);
        String before=wrapped.toString(),text=ControlCognitivePresentation.render(wrapped);
        require(text.equals("Unique exact solution\nColumn 1 (\"x\") = -1/3\nColumn 2 (\"x\") = 2/3\n"),
            "A unique solution assigned two different values to the same visible variable");
        require(before.equals(wrapped.toString()),"Disambiguating columns mutated the solver output");
        result.put("names",new JSONArray().put("x").put("X"));
        require(ControlCognitivePresentation.render(result).equals("Unique exact solution\nx = -1/3\nX = 2/3\n"),
            "Distinct case-sensitive names were unnecessarily relabeled");
        result.put("names",new JSONArray().put("débit").put("de\u0301bit"));
        require(ControlCognitivePresentation.render(wrapped).equals(
            "Unique exact solution\nColumn 1 (\"débit\") = -1/3\nColumn 2 (\"de\u0301bit\") = 2/3\n"),
            "Canonically identical names hid two distinct columns or lost the original spelling");
        result.put("names",new JSONArray().put("x₁").put("x1"));
        require(ControlCognitivePresentation.render(result).equals("Unique exact solution\nx₁ = -1/3\nx1 = 2/3\n"),
            "Compatibility normalization conflated a subscript with an ordinary digit");
        result.put("status","underdetermined").put("names",new JSONArray().put("x").put("x").put("x [2]"))
            .put("particular",new JSONArray().put("1/3").put("0").put("0"))
            .put("nullspace",new JSONArray().put(new JSONArray().put("-1").put("1").put("0"))
                .put(new JSONArray().put("-1").put("0").put("1")));
        text=ControlCognitivePresentation.render(result,1200);
        require(text.contains("Column 1 (\"x\") = 1/3\nColumn 2 (\"x\") = 0\nColumn 3 (\"x [2]\") = 0\n")&&
            text.contains("Direction 1: Column 1 (\"x\") = -1, Column 2 (\"x\") = 1, Column 3 (\"x [2]\") = 0\n")&&
            text.contains("Direction 2: Column 1 (\"x\") = -1, Column 2 (\"x\") = 0, Column 3 (\"x [2]\") = 1\n"),
            "Particular and nullspace coordinates did not share the same column identity");
        result.put("names",new JSONArray().put("").put("a\nb").put("z"));
        require(ControlCognitivePresentation.render(wrapped).contains("Column 1 (\"\") = 1/3\nColumn 2 (\"a\\nb\") = 0\n"),
            "A blank or multiline column name broke the assignment boundaries");
        result.put("names",new JSONArray().put("a\nb").put("b").put("z"));
        text=ControlCognitivePresentation.render(wrapped,1200);
        require(text.contains("Column 1 (\"a\\nb\") = 1/3\nColumn 2 (\"b\") = 0\n")&&
            text.contains("Direction 1: Column 1 (\"a\\nb\") = -1, Column 2 (\"b\") = 1, Column 3 (\"z\") = 0\n"),
            "A distinct multiline name created a second assignment to b");
    }
    private static void contradictions()throws Exception{
        // x + 2y = 1/3 and 2x + 4y = 1/2 give 0 = -1/6 after elimination.
        JSONObject certificate=new JSONObject().put("zero_left",new JSONArray().put("0").put("0"))
            .put("nonzero_right","-1/6").put("row_combination",new JSONArray().put("-2").put("1"));
        JSONObject verification=new JSONObject().put("certificate_recomputed",true);
        JSONObject result=new JSONObject().put("schema","asterion.control.exact-linear-result/1")
            .put("status","inconsistent").put("variables",2).put("certificate",certificate).put("verification",verification);
        JSONObject wrapped=new JSONObject().put("ok",true).put("result",result);
        String before=wrapped.toString(),text=ControlCognitivePresentation.render(wrapped,1200);
        require(text.startsWith("No solution")&&text.contains("Contradiction: 0 = -1/6\n")&&
            text.contains("Equation weights (input order): [-2, 1]"),"Verified contradiction was hidden");
        require(before.equals(wrapped.toString()),"Rendering changed the original certificate");
        certificate.put("nonzero_right","1/6");
        require(ControlCognitivePresentation.render(result).contains("Contradiction: 0 = 1/6\n"),
            "Opposite signed contradictions became indistinguishable");
        // x = 2, y = -1, (9/5)y = -58/35: row 3 minus (9/5) row 2 leaves 0 = 1/7.
        String status="No solution satisfies all equations.\n";
        String verified=status+"\nThe elimination certificate was independently recomputed.";
        certificate.put("nonzero_right","1/7").put("row_combination",new JSONArray().put("0").put("-9/5").put("1"));
        String exact=verified+"\nContradiction: 0 = 1/7\nEquation weights (input order): [0, -9/5, 1]";
        require(exact.equals(ControlCognitivePresentation.render(result,exact.length()))&&
            exact.equals(ControlCognitivePresentation.render(wrapped,1200)),"Sparse signed weights lost their input positions");
        result.remove("verification");
        require(status.equals(ControlCognitivePresentation.render(result)),"Raw certificate alone was promoted to proof");
        result.put("verification",verification);
        for(Object flag:new Object[]{false,"true",1,JSONObject.NULL}){
            verification.put("certificate_recomputed",flag);
            require(status.equals(ControlCognitivePresentation.render(wrapped)),"Untyped or failed replay disclosed a proof");
        }
        verification.put("certificate_recomputed",true);
        result.remove("certificate");
        require(verified.equals(ControlCognitivePresentation.render(wrapped)),"Missing details should leave only the verified summary");
        result.put("certificate",certificate);
        for(JSONArray weights:new JSONArray[]{new JSONArray(),new JSONArray().put("0").put("0").put("0"),
                new JSONArray().put("0").put("1/0").put("1"),new JSONArray().put("0").put(1).put("1")}){
            certificate.put("row_combination",weights);
            require(verified.equals(ControlCognitivePresentation.render(result)),"Invalid row weights produced a contradiction");
        }
        certificate.put("row_combination",new JSONArray().put("-2").put("1"));
        String ratio="1/"+"9".repeat(1300);
        certificate.put("nonzero_right",ratio);
        text=ControlCognitivePresentation.render(result,1200);
        require(text.length()<=1200&&!text.contains("Contradiction:")&&text.contains("complete evidence"),
            "A truncated contradiction looked like a smaller fraction");
        certificate.put("nonzero_right","1/6").put("row_combination",new JSONArray().put(ratio).put("1"));
        text=ControlCognitivePresentation.render(wrapped,1200);
        require(text.contains("Contradiction: 0 = 1/6\n")&&!text.contains("Equation weights")&&text.contains("complete evidence"),
            "A partial row combination was presented as complete");
        for(String invalid:new String[]{"0","1/0","not a number"}){
            certificate.put("nonzero_right",invalid);
            require(!ControlCognitivePresentation.render(result).contains("Contradiction:"),"Invalid exact contradiction shown");
        }
        certificate.put("nonzero_right","1/6").put("zero_left",new JSONArray().put("0").put("1"));
        require(!ControlCognitivePresentation.render(result).contains("Contradiction:"),"Nonzero coefficients rendered as zero");
    }
    private static void hypothesisLabels()throws Exception{
        JSONObject observation=new JSONObject().put("proof","sensor").put("hypothetical",false);
        JSONObject assumption=new JSONObject().put("proof","forecast").put("hypothetical",true);
        JSONArray assumed=new JSONArray().put(assumption),observed=new JSONArray().put(observation);
        JSONObject row=new JSONObject().put("query",new JSONObject().put("predicate","rain")
            .put("args",new JSONArray().put("Paris"))).put("status","supported").put("support",assumed);
        JSONObject result=new JSONObject().put("schema","asterion.control.grounded-reasoning/1")
            .put("queries",new JSONArray().put(row)).put("verification",new JSONObject().put("proof_replayed",true));
        String text=ControlCognitivePresentation.render(result);
        require(text.contains("Supported (hypothetical evidence only)")&&text.contains("independently replayed"),
            "Proof replay was mistaken for observed support");
        row.put("support",new JSONArray().put(observation).put(assumption));
        require(ControlCognitivePresentation.render(result).contains("Supported (includes hypothetical evidence)"),
            "Mixed provenance was flattened");
        row.put("status","both").put("support",observed).put("opposition",assumed);
        require(ControlCognitivePresentation.render(result).contains("Conflicting evidence (opposition: hypothetical evidence only)"),
            "A hypothetical objection was presented as an observed conflict");
        row.put("status","refuted").put("support",JSONObject.NULL);
        require(ControlCognitivePresentation.render(result).contains("Refuted (hypothetical evidence only)"),
            "Hypothetical refutation was not qualified");
        row.put("status","supported").put("support",new JSONArray().put(observation)
            .put(new JSONObject().put("proof","sensor2").put("hypothetical",false))).put("opposition",JSONObject.NULL);
        require(ControlCognitivePresentation.render(result).startsWith("rain(Paris) — Supported\n"),
            "Corroborated support changed");
        row.put("support",new JSONArray().put(new JSONObject().put("hypothetical","false")));
        require(ControlCognitivePresentation.render(result).contains("Supported (provenance unknown)"),
            "A string was treated as a typed proof flag");
        row.put("status","unknown").put("support",JSONObject.NULL);
        result.put("verification",new JSONObject().put("proof_replayed","true"));
        require(ControlCognitivePresentation.render(result).equals("rain(Paris) — Unknown\n"),
            "Unknown or unverified evidence was promoted");
        row.put("status","supported").put("support",assumed);
        row.optJSONObject("query").put("args",new JSONArray().put("x".repeat(1178)));
        String limited=ControlCognitivePresentation.render(result,1200);
        require(limited.length()<=1200&&!limited.contains("Supported")&&limited.contains("complete evidence"),
            "A preview cut the qualification off a hypothetical result");
        row.optJSONObject("query").put("args",new JSONArray().put("Paris"));
        result.put("counterfactual",new JSONObject().put("isolated",true).put("base_modified",false));
        require(ControlCognitivePresentation.render(result).startsWith("Counterfactual scenario"),
            "An isolated branch was presented as the base result");
    }
    private static JSONObject query(String name,boolean negative,String... values)throws Exception{
        JSONArray args=new JSONArray();for(String value:values)args.put(value);
        JSONObject atom=new JSONObject().put("predicate",name).put("negative",negative).put("args",args);
        return new JSONObject().put("query",atom).put("status","unknown")
            .put("support",JSONObject.NULL).put("opposition",JSONObject.NULL);
    }
    private static void incompleteGroundedEvidence()throws Exception{
        JSONObject partial=new JSONObject().put("schema","asterion.control.grounded-reasoning/1")
            .put("status","checkpointed").put("queries",new JSONArray().put(query("ready",false,"task")))
            .put("checkpoint",new JSONObject().put("input_digest","synthetic").put("derivations",new JSONArray()))
            .put("verification",new JSONObject().put("proof_replayed",true));
        String direct=ControlCognitivePresentation.render(partial);
        require(direct.contains("Reasoning is unfinished")&&direct.contains("Unknown so far")&&
            direct.contains("does not establish closure")&&!direct.contains("saved"),
            "An unsaved partial proof was presented as durable or closed: "+direct);
        JSONObject blocked=new JSONObject().put("ok",true).put("blocked",true)
            .put("objectiveComplete",false).put("result",partial);
        require(direct.equals(ControlCognitivePresentation.render(blocked)),
            "A wrapped partial objective lost its evidence or changed its qualification");
        JSONObject sliceComplete=new JSONObject(partial.toString()).put("status","complete");
        String outerIncomplete=ControlCognitivePresentation.render(blocked.put("result",sliceComplete));
        require(outerIncomplete.contains("Reasoning is unfinished")&&outerIncomplete.contains("Unknown so far"),
            "Compute completion overrode the unfinished objective");
        JSONObject accepted=new JSONObject(partial.toString()).put("objectiveComplete",false)
            .put("continuationSaved",true).put("blockKind","reasoning_checkpoint").put("reason","reasoning_checkpointed");
        require(ControlCognitivePresentation.render(accepted).contains("A verified step is saved."),
            "The typed task checkpoint was not distinguished from a direct result");
        accepted.put("continuationSaved","true");
        require(!ControlCognitivePresentation.render(accepted).contains("saved"),
            "A string was treated as durable acknowledgement");
        accepted.put("reason","reasoning_no_progress").put("continuationSaved",false);
        require(ControlCognitivePresentation.render(accepted).contains("did not advance"),
            "A no-progress stop was presented as an automatic retry");
        for(int budget=0;budget<=direct.length()+2;budget++){
            String limited=ControlCognitivePresentation.render(partial,budget);
            require(limited.length()<=budget&&(!limited.contains("ready(task)")||
                limited.contains("Reasoning is unfinished")&&limited.contains("Unknown so far")),
                "A clipped preview lost its partial qualification");
        }
    }
    private static void rejectedGroundedEvidence()throws Exception{
        // A replayed proof can still be rejected, e.g. when a resumed query digest changed.
        JSONObject query=query("done",false).put("status","supported")
            .put("support",new JSONArray().put(new JSONObject().put("proof","derived:2").put("hypothetical",false)));
        JSONObject report=new JSONObject().put("schema","asterion.control.grounded-reasoning/1")
            .put("status","complete").put("queries",new JSONArray().put(query))
            .put("verification",new JSONObject().put("proof_replayed",true).put("query_digest","c".repeat(64)));
        JSONObject rejection=new JSONObject().put("blocked",true).put("objectiveComplete",false)
            .put("continuationSaved",false).put("reason","reasoning_checkpoint_invalid").put("blockKind","reasoning_checkpoint_invalid");
        JSONObject rejected=new JSONObject(rejection.toString());
        for(String key:new String[]{"schema","status","queries","verification"})rejected.put(key,report.get(key));
        JSONObject outer=new JSONObject(rejection.toString()).put("result",report);
        JSONObject nested=new JSONObject().put("ok",true).put("objectiveComplete",false).put("result",rejected);
        for(JSONObject value:new JSONObject[]{rejected,outer,nested,rejection.put("status","proof_rejected")}){
            String before=value.toString();
            for(int budget:new int[]{1200,50000}){
                String shown=ControlCognitivePresentation.render(value,budget);
                require(shown!=null&&shown.contains("rejected")&&shown.contains("could not be verified")
                    &&!shown.contains("done(")&&!shown.contains("replayed")&&!shown.contains("Supported"),
                    "Rejected receipt was presented as a conclusion: "+shown);
            }
            require(before.equals(value.toString()),"Rejected evidence was altered");
        }
        rejected.put("status","checkpointed");
        for(int budget=0;budget<=150;budget++){
            String shown=ControlCognitivePresentation.render(rejected,budget);
            require(shown.length()<=budget&&!shown.contains("Supported")&&!shown.contains("replayed"),
                "A clipped preview promoted rejected evidence");
        }
        String verified=ControlCognitivePresentation.render(report);
        require(verified.contains("done() — Supported")&&verified.contains("independently replayed"),
            "A separate verified result lost its conclusion");
        require(ControlCognitivePresentation.render(new JSONObject().put("reason","reasoning_checkpoint_invalid"))==null,
            "A reason string alone turned an unrelated record into a rejected proof");
    }
    private static void distinctQueries()throws Exception{
        JSONObject city=query("location",false,"Paris, France").put("status","supported")
            .put("support",new JSONArray().put(new JSONObject().put("proof","place").put("hypothetical",false)));
        JSONArray queries=new JSONArray().put(city).put(query("location",false,"Paris","France"))
            .put(query("!rain",false,"Paris")).put(query("rain",true,"Paris"))
            .put(query("reading",false,"-2.50","+1/3"))
            .put(query("note",false,"one\u0085two\u2028three\u2029four"))
            .put(query("note",false,"one\ntwo")).put(query("note",false,"one\\ntwo"));
        JSONObject result=new JSONObject().put("schema","asterion.control.grounded-reasoning/1")
            .put("status","complete").put("queries",queries);
        String before=result.toString(),text=ControlCognitivePresentation.render(result);
        require(text.startsWith("location(\"Paris, France\") — Supported\nlocation(Paris, France) — Unknown\n"),
            "One place name and two separate arguments looked identical");
        require(text.contains("\"!rain\"(Paris) — Unknown\n!rain(Paris) — Unknown\n"),
            "Literal predicate name was rendered as explicit negation");
        require(text.contains("reading(-2.50, +1/3) — Unknown\n"),"Ordinary signed values changed");
        require(text.split("\\R",-1).length==queries.length()+1,"One query spanned multiple result rows");
        require(text.endsWith("note(\"one\\ntwo\") — Unknown\nnote(\"one\\\\ntwo\") — Unknown\n"),
            "Embedded line break escaped its record or became a literal backslash");
        require(before.equals(result.toString()),"Query formatting mutated typed evidence");
    }
    private static void sourcePreviews()throws Exception{
        // Fields from an actual source-structure receipt for 33 two-line Python functions.
        String hash="9d5ef08c9187a451b2d755118710f603a100c92cf4734f8c341d03be7f536632";
        JSONArray symbols=new JSONArray();
        for(int i=1;i<=33;i++)symbols.put(new JSONObject().put("kind","function")
            .put("name","transform_"+i).put("line",2*i-1));
        JSONObject file=new JSONObject().put("path","transforms.py").put("lines",66)
            .put("source_sha256",hash).put("symbols",symbols);
        JSONObject result=new JSONObject().put("schema","asterion.control.source-structure/1")
            .put("files",new JSONArray().put(file)).put("calls",new JSONArray()).put("dependencies",new JSONArray());
        JSONObject wrapped=new JSONObject().put("ok",true).put("result",result);
        String before=wrapped.toString(),full=ControlCognitivePresentation.render(result);
        require(full.contains("transform_33 · line 65\nSource SHA-256: "+hash+"\n\n")&&
            full.contains("0 observed call sites. 0 dependency references."),"Full source evidence changed");
        for(int budget:new int[]{1000,1200,full.length(),12000,50000}){
            String text=ControlCognitivePresentation.render(result,budget);
            require(text.length()<=budget&&text.equals(ControlCognitivePresentation.render(wrapped,budget)),
                "Activity would truncate a direct or wrapped source preview at "+budget);
            require(text.startsWith("transforms.py · 66 lines\n  function transform_1 · line 1\n")&&
                text.contains("Source SHA-256: "+hash+"\n")&&text.contains("compiler"),
                "First symbol, complete digest or call-target limitation lost");
            for(String line:text.split("\n"))if(line.startsWith("  "))
                require(full.contains("\n"+line+"\n"),"A source symbol was clipped");
            require(budget<full.length()?text.contains("complete evidence"):text.equals(full),
                "Missing omission notice or exact-fit output changed");
        }
        String small=ControlCognitivePresentation.render(wrapped,160);
        require(small.length()<=160&&small.contains("SHA-256 omitted")&&!small.contains(hash.substring(0,4)),
            "A partial source digest was exposed");
        require(before.equals(wrapped.toString()),"Source presentation changed the evidence");
    }
    private static void blockedResults()throws Exception{
        String reason="A withheld source-domain observation is still required";
        JSONObject task=new JSONObject().put("ok",true).put("blocked",true).put("objectiveComplete",false)
            .put("blockKind","independent_evidence").put("competence_acquired",false).put("reason",reason)
            .put("source","retained candidate ".repeat(100))
            .put("verification",new JSONObject().put("validation_passed",false).put("observed_counterexample",17));
        String original=task.toString(),text=ControlCognitivePresentation.render(task,1200);
        require(text!=null&&text.startsWith("Objective blocked")&&text.contains(reason)&&
            text.indexOf("Observed counterexample: 17")>text.indexOf(reason)&&!text.contains("retained candidate"),
            "Returned computation obscured the blocker or counterexample");
        require(original.equals(task.toString()),"Blocked summary mutated retained evidence");
        String estimate="340282366920938463463374607431768211200";
        JSONObject nativeResult=new JSONObject().put("schema","asterion.control.induction-result/1")
            .put("status","resource_blocked").put("candidate_constructed",false)
            .put("reason","feature-matrix admission exceeds the host memory grant")
            .put("estimated_matrix_bytes",estimate).put("memory_grant",9007199254740993L);
        text=ControlCognitivePresentation.render(nativeResult);
        require(text!=null&&text.startsWith("Computation blocked")&&text.contains("Estimated working memory: "+estimate+" bytes")&&
            text.contains("Memory grant: 9007199254740993 bytes"),"Estimate or memory grant lost precision");
        task.remove("verification");
        task.put("status","qualification_blocked").put("synthesis",nativeResult);
        text=ControlCognitivePresentation.render(new JSONObject().put("ok",true).put("result",task));
        require(text.startsWith("Objective blocked")&&text.indexOf("feature-matrix admission")>text.indexOf(reason)&&
            text.contains(estimate),"Outer blocker or nested reason was lost");
        task.put("result",new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","unique"));
        require(ControlCognitivePresentation.render(task).startsWith("Objective blocked"),
            "A nested result superseded its blocked objective");
        int cutoff=text.indexOf(estimate)+12;
        String limited=ControlCognitivePresentation.render(task,cutoff);
        require(limited.length()<=cutoff&&!limited.contains(estimate.substring(0,12))&&limited.contains("complete evidence"),
            "A clipped byte count was presented as a smaller estimate");
        nativeResult.remove("estimated_matrix_bytes");
        nativeResult.put("memory_grant",1.8446744073709552E19);
        text=ControlCognitivePresentation.render(nativeResult);
        require(!text.contains("Estimated working memory:")&&text.contains("Memory grant: exact byte count unavailable"),
            "Absent or floating counters were shown as exact byte counts");
        nativeResult.put("status","candidate_constructed").put("candidate_constructed",true);
        require(ControlCognitivePresentation.render(nativeResult)==null,"Unrelated result was treated as blocked");
        nativeResult.remove("reason");nativeResult.remove("memory_grant");
        JSONObject checks=new JSONObject().put("validation_passed",false).put("validation_status","unexecuted");
        nativeResult.put("verification",checks);
        require(ControlCognitivePresentation.render(task).contains("Validation was not run."),
            "Missing validation was mistaken for a failed check");
        nativeResult.put("status","candidate_rejected");checks.put("validation_status","failed");
        require(ControlCognitivePresentation.render(task).contains("Validation failed."),
            "A rejected candidate lost its failed validation");
        task.remove("reason");task.put("status","validated_source_only");
        nativeResult.put("status","candidate_constructed");
        checks.put("validation_status","passed").put("validation_passed","true");
        require(!ControlCognitivePresentation.render(task).contains("passed validation"),
            "Untyped validation promoted to success");
        checks.put("validation_passed",true);
        text=ControlCognitivePresentation.render(task);
        require(text.startsWith("Objective blocked")&&text.contains("source passed validation")&&
            text.contains("Independent evidence"),"Source-only validation was lost or treated as acquisition");
        require(ControlCognitivePresentation.render(new JSONObject().put("ok",false).put("result",task.opt("result")))==null,
            "A failed response displayed the nested result as successful");
    }
    private static void publicResearchDelivery()throws Exception{
        JSONObject positive=new JSONObject().put("factId","a").put("sourceRoot","source-a").put("sourceReceiptSha256","a".repeat(64)).put("url","https://research.example/a").put("sourceSpan",new JSONArray().put(0).put(44)).put("originalSpan","The observation reports a consistent increase.").put("atom",new JSONObject().put("negative",false));
        JSONObject negative=new JSONObject().put("factId","b").put("sourceRoot","source-b").put("sourceReceiptSha256","b".repeat(64)).put("url","https://research.example/b").put("sourceSpan",new JSONArray().put(0).put(40)).put("originalSpan","The observation reports no such increase.").put("atom",new JSONObject().put("negative",true));
        JSONObject cluster=new JSONObject().put("sourceAgreementStatus","opposed-source-claims").put("objectiveDirectEvidenceScore",4)
            .put("sourceTruthEstablished",false).put("sourceIndependenceEstablished",false)
            .put("affirmedWitnesses",new JSONArray().put(positive)).put("deniedWitnesses",new JSONArray().put(negative));
        JSONObject evaluation=new JSONObject().put("schema","asterion.control.objective-grounded-research-claim-graph/1").put("state","relevant-source-opposition-retained")
            .put("originalObjective","Compare observations").put("objectiveTruthEstablished",false).put("fullObjectiveCoverageEstablished",false)
            .put("actualUnresolvedSourceSegmentCount",3).put("actualFailedSourceCount",1).put("rankedClaimClusters",new JSONArray().put(cluster));
        JSONObject discovery=new JSONObject().put("originalObjective","Compare observations").put("state","frontier-exhausted").put("sourceTruthIndependentlyEstablished",false)
            .put("actualCompletedObservations",new JSONArray().put(new JSONObject()).put(new JSONObject()).put(new JSONObject()));
        JSONObject research=new JSONObject().put("schema","asterion.control.hybrid-research-comparison/1").put("state","completed").put("originalObjective","Compare observations").put("sourceTruthIndependentlyEstablished",false).put("externalEffectsAuthorized",false)
            .put("claims",new JSONArray().put(positive).put(negative)).put("objectiveEvaluation",evaluation);
        JSONObject result=new JSONObject().put("schema","asterion.control.public-discovery-work-task/1").put("state","completed-source-comparison").put("complete",true).put("objectiveComplete",false).put("externalEffectsAuthorized",false).put("crossOriginFetchAuthorized",false)
            .put("discovery",discovery).put("research",research);
        String full=ControlCognitivePresentation.render(result,1200);
        require(full.contains(positive.getString("originalSpan"))&&full.contains(negative.getString("originalSpan"))&&full.contains("3 source reads; 1 failed")&&full.contains("3 unresolved source segments")&&full.contains("not established"),"Native source evidence or qualifications were not delivered");
        String compact=ControlCognitivePresentation.render(new JSONObject().put("result",result),290);
        require(compact.length()<=290&&compact.contains("opposing")&&!compact.contains("reports:"),"Opposing claims must not be separated by a presentation budget");
        JSONObject mismatched=new JSONObject().put("factId","b").put("sourceRoot","source-b").put("sourceReceiptSha256","c".repeat(64)).put("url","https://research.example/b").put("sourceSpan",negative.getJSONArray("sourceSpan")).put("originalSpan",negative.getString("originalSpan"));
        cluster.put("deniedWitnesses",new JSONArray().put(mismatched));
        require(!ControlCognitivePresentation.render(result,1200).contains("reports:"),"Changed witness identity must not deliver only one side of opposition");
        result.put("state","completed-with-unavailable-sources");
        require(ControlCognitivePresentation.render(result,1200).contains("No source body could be captured"),"Failed public source retrieval must be communicated");
    }
    public static void main(String[] args)throws Exception{
        JSONObject zero=new JSONObject().put("schema","asterion.control.interaction-result/1")
            .put("state","unresolved").put("objectiveComplete",false)
            .put("blocker",new JSONObject().put("kind","undefined-division"))
            .put("answer","stale result");
        var reply=ControlCognitivePresentation.interaction(zero);
        require(reply.state().equals("unresolved")&&reply.text().contains("zero")&&!reply.text().contains("stale"),
            "Undefined division must not read back a stale value or suggest a language failure");
        contradictions();
        publicResearchDelivery();
        linearColumnIdentity();
        sourcePreviews();
        distinctQueries();
        blockedResults();
        hypothesisLabels();
        incompleteGroundedEvidence();
        rejectedGroundedEvidence();
        JSONObject unique=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","unique").put("names",new JSONArray().put("voltage").put("current")).put("particular",new JSONArray().put("31/7").put("-2/9"));
        String text=ControlCognitivePresentation.render(unique);require(text.contains("voltage = 31/7")&&text.contains("current = -2/9"),"Exact values lost their variable identity");require(!text.contains("independently"),"Absent verification was invented");
        unique.put("verification",new JSONObject().put("certificate_recomputed",true).put("original_residuals",new JSONArray().put("0").put("0")));require(ControlCognitivePresentation.render(unique).contains("independently recomputed"),"Actual certificate receipt was not shown");
        exactPreviews(unique);
        JSONObject family=new JSONObject(unique.toString()).put("status","underdetermined").put("nullspace",new JSONArray().put(new JSONArray().put("1").put("2")));text=ControlCognitivePresentation.render(family);require(text.contains("family of solutions")&&!text.contains("Unique"),"Underdetermined system falsely presented as unique");
        JSONObject checks=family.getJSONObject("verification");
        for(Object flag:new Object[]{false,"true",1,JSONObject.NULL}){
            checks.put("nullspace_recomputed",flag);
            require(text.equals(ControlCognitivePresentation.render(family)),"Untyped or failed direction check claimed verification");
        }
        checks.put("nullspace_recomputed",true);
        require((text+" Every solution direction was independently checked.").equals(ControlCognitivePresentation.render(family)),
            "Verified direction check missing from the exact family");
        JSONObject impossible=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","inconsistent");require(ControlCognitivePresentation.render(impossible).startsWith("No solution"),"Inconsistency was hidden");
        JSONObject reasoning=new JSONObject().put("schema","asterion.control.grounded-reasoning/1").put("queries",new JSONArray().put(new JSONObject().put("query",new JSONObject().put("predicate","valid").put("args",new JSONArray().put("candidate"))).put("status","both")).put(new JSONObject().put("query",new JSONObject().put("predicate","safe").put("args",new JSONArray().put("candidate"))).put("status","unknown")));
        text=ControlCognitivePresentation.render(reasoning);require(text.contains("Conflicting evidence")&&text.contains("Unknown"),"Conflict or uncertainty was flattened");require(!text.contains("independently replayed"),"Missing proof replay was claimed");
        System.out.println("cognitive_presentation_passed: exact mappings, incomplete evidence, solution families, conflicts and unknowns");
    }
}
