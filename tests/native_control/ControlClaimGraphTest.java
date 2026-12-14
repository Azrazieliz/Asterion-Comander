package com.asterion.control;
import org.json.*;
import java.util.List;
public final class ControlClaimGraphTest {
    private static JSONObject prior;
    private static int n;
    // Simulate only the explicit no-parse boundary. Claim inference, context
    // serialization and delivery run production code.
    static JSONObject turn(String input,String status)throws Exception{
        JSONObject output=new JSONObject().put("schema","asterion.control.interaction-result/1").put("state","unresolved")
            .put("context",new JSONObject()).put("blocker",new JSONObject().put("kind","linguistic-or-formal-evidence"));
        ControlClaimGraph.supplement(output,prior,input,"turn-"+(++n),"auto",32L<<20,()->false);
        if(!status.equals(output.getJSONObject("answers").getString("status")))throw new AssertionError(input+" "+output);
        prior=new JSONObject(output.getJSONObject("context").getJSONObject("localClaims").toString());
        if(output.getBoolean("objectiveComplete")&&!ControlCognitivePresentation.interaction(output).state().equals("completed"))
            throw new AssertionError("missing delivery "+input);
        return output;
    }
    private static void persistedConversation()throws Exception{
        java.nio.file.Path root=java.nio.file.Files.createTempDirectory("explanatory-claims");
        String[] turns={"Every rill is porous. Arven is a rill.","Is Arven porous?","Is Arven porous?"};
        for(int i=0;i<turns.length;i++){
            ControlCognitiveStore store=new ControlCognitiveStore(root.resolve("memory").toFile(),new javax.crypto.spec.SecretKeySpec(new byte[16],"AES"),true);
            ControlNativeCognition host=new ControlNativeCognition(store);
            ControlNativeCognition.Kernel unresolved=q->{
                if(q.getString("operation").equals("cognition.language.bootstrap"))
                    return new JSONObject().put("model",new JSONObject().put("revision","fixture")).put("originalSources",new JSONArray()).put("annotationProducer","host-test");
                return new JSONObject().put("schema","asterion.control.interaction-result/1").put("state","unresolved")
                    .put("checkpoint",new JSONObject().put("digest","terminal"))
                    .put("blocker",new JSONObject().put("kind","linguistic-or-formal-evidence"))
                    .put("context",new JSONObject().put("sourceDependencies",new JSONArray().put(q.getString("sourceId")))
                        .put("modelRevision","fixture").put("knowledge",new JSONObject()).put("selfModel",new JSONObject()));
            };
            try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(root.resolve("tasks").toFile(),
                (q,e)->host.run(q,e,unresolved).put("ok",true),ControlCognitiveTasksTest.codec())){
                tasks.updateHealth(ControlCognitiveTasksTest.health());tasks.setExecutionAvailable(true);
                String id="claim-"+i;
                JSONObject request=new JSONObject().put("operation","cognition.converse").put("text",turns[i])
                    .put("objectiveId",id).put("requestId",id).put("conversation_id","dialogue");
                tasks.submit(new JSONObject().put("id",id).put("request",request).put("objective",turns[i]).put("replaySafe",true).put("memoryBytes",1<<25));
                JSONObject observed=ControlCognitiveTasksTest.awaitState(tasks,id,i==2?"blocked":"completed").getJSONObject("result");
                String expected=List.of("attributed-claim","supported","unknown").get(i);
                if(!expected.equals(observed.getJSONObject("answers").getString("status")))throw new AssertionError(observed);
                if(i==1){
                    String source=observed.getJSONObject("answers").getJSONArray("proof").getJSONObject(0).getString("sourceId");
                    store.apply("source.delete",new JSONObject().put("id",source),"conversation:dialogue");
                    tasks.discardSource(source);
                }
            }
        }
        System.out.println("Claim context restart and source withdrawal passed");
    }
    public static void main(String[] args)throws Exception{
        persistedConversation();
        turn("Every neral is porous. If something is porous and cold, then it is fragile.","attributed-claim");
        turn("Irion is a neral. It is cold.","attributed-claim");
        JSONObject yes=turn("Is Irion fragile?","supported");
        if(yes.getJSONObject("answers").getJSONArray("proof").length()!=4)throw new AssertionError("proof");
        turn("Irion is not cold.","attributed-claim");
        turn("Is Irion fragile?","inconsistent");
        turn("Correction: Irion is cold.","attributed-claim");
        turn("Is Irion fragile?","supported");
        turn("Est-ce que Lune est fragile ?","unknown");
        turn("Neral signifie zélite. Poreux means porous.","attributed-claim");
        turn("Lune est une zélite. Chaque zélite est bleue.","attributed-claim");
        turn("Est-ce que Lune est bleue?","supported");
        turn("Est-ce que Lune est poreux?","supported");
        turn("Translate neral into French.","supported");
        turn("Neral signifie zircon.","attributed-claim");
        turn("Translate neral into French.","unknown");
        turn("Is Lune porous?","unknown");
        turn("No zélite is metallic.","attributed-claim");
        turn("Is Lune metallic?","refuted");
        turn("All zélites are green.","attributed-claim");
        turn("Is Lune green?","supported");
        turn("If x supplies y and y cools z, then x supports z.","attributed-claim");
        turn("Tara supplies Elin. Elin cools Bex. Rill supplies Elin. Lute cools Aven.","attributed-claim");
        JSONObject roles=turn("Who supports Bex?","supported").getJSONObject("answers");
        if(!roles.getJSONArray("subjects").toString().equals("[\"rill\",\"tara\"]")||roles.getJSONArray("proof").length()!=5)
            throw new AssertionError("role join "+roles);
        turn("Who supports Aven?","unknown");
        turn("Si x alimente y et y refroidit z, alors z requiert x.","attributed-claim");
        turn("Sol alimente Nuit. Nuit refroidit Mer.","attributed-claim");
        if(!turn("Qui requiert Sol ?","supported").getString("answer").contains("mer"))throw new AssertionError("inverse role");
        turn("If x reaches y and y reaches z, then x reaches z.","attributed-claim");
        turn("Amber reaches Blue. Blue reaches Cyan. Cyan reaches Amber.","attributed-claim");
        if(turn("What reaches Blue?","supported").getJSONObject("answers").getJSONArray("subjects").length()!=3)
            throw new AssertionError("cyclic closure");
        System.out.println("Claim graph turns "+n+", bilingual join, conflicting support, correction, ambiguity, inflection and abstention");
    }
}
