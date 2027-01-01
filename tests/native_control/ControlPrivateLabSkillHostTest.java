package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host guard regression. No synthetic receipt is evidence of native execution. */
public final class ControlPrivateLabSkillHostTest {
    private static void rejected(Throwing action)throws Exception {
        try{action.run();throw new AssertionError("Expected rejection");}catch(SecurityException|IllegalArgumentException expected){}
    }
    interface Throwing{void run()throws Exception;}
    public static void main(String[] args)throws Exception {
        JSONObject input=new JSONObject().put("events",new JSONArray().put(new JSONObject().put("new",true)));
        ControlPrivateLabSkill.interactionInputs(input);
        rejected(()->ControlPrivateLabSkill.interactionInputs(new JSONObject().put("events",new JSONArray())));
        rejected(()->ControlPrivateLabSkill.interactionInputs(new JSONObject().put("events",new JSONArray().put("not an object"))));
        rejected(()->ControlPrivateLabSkill.interactionInputs(new JSONObject(input.toString()).put("observations",new JSONArray().put(7))));
        JSONObject program=new JSONObject().put("schema","asterion.program/1").put("body",new JSONObject().put("op","input"));
        String programPin="a".repeat(64),inputPin="b".repeat(64);
        JSONObject state=new JSONObject().put("program",program).put("input",input).put("programDigest",programPin).put("inputDigest",inputPin);
        JSONObject checkpoint=new JSONObject().put("state",state),receipt=new JSONObject().put("sourceProgramDigest",programPin).put("inputDigest",inputPin);
        ControlPrivateLabSkill.verifyHistoryCursor(checkpoint,receipt,program,input,programPin);
        JSONObject changedInput=new JSONObject().put("events",new JSONArray().put(new JSONObject().put("new",false)));
        rejected(()->ControlPrivateLabSkill.verifyHistoryCursor(checkpoint,receipt,program,changedInput,programPin));
        rejected(()->ControlPrivateLabSkill.verifyHistoryCursor(checkpoint,receipt,new JSONObject(program.toString()).put("body",new JSONObject().put("op","const")),input,programPin));
        rejected(()->ControlPrivateLabSkill.verifyHistoryCursor(checkpoint,new JSONObject(receipt.toString()).put("inputDigest","c".repeat(64)),program,input,programPin));
        rejected(()->ControlPrivateLabSkill.verifyHistoryCursor(checkpoint,null,program,input,"c".repeat(64)));
        System.out.println("Private laboratory interaction input and frozen native cursor binding passed");
    }
}
