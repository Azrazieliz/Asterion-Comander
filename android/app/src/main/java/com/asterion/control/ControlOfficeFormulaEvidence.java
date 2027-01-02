package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;

/** Host admission for the existing pure native OOXML formula dependency
 * graph. Cached observations and native derivations remain distinct. */
final class ControlOfficeFormulaEvidence {
    private ControlOfficeFormulaEvidence(){}
    private record Cell(String sheet,String address){}
    private static Cell coordinate(JSONObject row)throws Exception{
        String sheet=row.getString("sheet"),address=row.getString("cell");if(sheet.isBlank()||!address.matches("[A-Z]{1,3}[1-9][0-9]{0,6}")||!NexusLibraryProtocol.sha(row.optString("partSha256")))throw new SecurityException("invalid original worksheet coordinate");
        return new Cell(sheet,address);
    }
    private static boolean scalar(Object value){return value==JSONObject.NULL||value instanceof String||value instanceof Number||value instanceof Boolean;}
    private static boolean same(Object a,Object b)throws Exception{return ControlCognitiveTasks.requestSha256(new JSONObject().put("v",a)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("v",b)));}
    private static Map<Cell,JSONObject> graph(JSONObject graph)throws Exception{
        if(graph==null||!"asterion.control.source-spreadsheet-formula-graph/1".equals(graph.opt("schema"))||!Boolean.FALSE.equals(graph.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(graph.opt("macrosOrExternalObjectsExecuted"))||!Boolean.TRUE.equals(graph.opt("originalCachedValuesUnchanged")))throw new SecurityException("original native pure formula graph required");
        JSONArray rows=graph.getJSONArray("actualDerivations");Map<Cell,JSONObject> out=new HashMap<>();int derived=0;
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i),source=row.getJSONObject("originalCell");Cell cell=coordinate(source);String formula=row.getString("actualOriginalFormula"),pin=NexusLibraryProtocol.hash(formula.getBytes(StandardCharsets.UTF_8));String state=row.getString("state");
            if(out.put(cell,row)!=null||!Boolean.TRUE.equals(source.opt("originalCellPresent"))||!pin.equals(row.opt("actualOriginalFormulaSha256"))||!pin.equals(source.opt("actualOriginalFormulaSha256"))||!Boolean.FALSE.equals(row.opt("cachedValueUsedForDerivation"))||!scalar(row.get("originalCachedValue"))||!scalar(row.get("derivedValue"))||!java.util.Set.of("derived","unresolved").contains(state))throw new SecurityException("original native formula row changed");
            if("derived".equals(state)){derived++;if(!row.isNull("unresolvedReason"))throw new SecurityException("derived original formula has unresolved reason");}
            else if(!row.isNull("derivedValue")||row.optString("unresolvedReason").isBlank())throw new SecurityException("unresolved original formula claimed value");
            JSONArray deps=row.getJSONArray("directOriginalDependencies");HashSet<Cell> unique=new HashSet<>();for(int j=0;j<deps.length();j++)if(!unique.add(coordinate(deps.getJSONObject(j))))throw new SecurityException("duplicate original formula dependency");row.getJSONArray("actualSourceRanges");
        }
        if(derived!=graph.getInt("actualDerivedFormulaCount")||!Boolean.valueOf(derived==rows.length()).equals(graph.opt("allOriginalFormulasResolved")))throw new SecurityException("original native formula count changed");
        return out;
    }
    /** Verify native derivations against the observed exact worksheet cells
     * when the native observer returns both together. */
    static Map<String,Map<String,JSONObject>> projection(JSONObject model)throws Exception{
        JSONObject g=model.optJSONObject("nativePureFormulaGraph");
        if(g==null||!"asterion.control.source-spreadsheet-formula-graph/1".equals(g.opt("schema")))return Map.of();
        Map<Cell,JSONObject> rows=graph(g);Map<String,Map<String,JSONObject>> found=new HashMap<>();
        Map<String,String> partPins=new HashMap<>();Map<Cell,JSONObject> originalCells=new HashMap<>();
        JSONArray sheets=model.getJSONArray("worksheets");for(int i=0;i<sheets.length();i++){JSONObject sheet=sheets.getJSONObject(i);String name=sheet.getString("name"),part=sheet.getString("partSha256");JSONArray cells=sheet.getJSONArray("cells");
            if(partPins.put(name,part)!=null||!NexusLibraryProtocol.sha(part))throw new SecurityException("original worksheet identity changed");
            for(int j=0;j<cells.length();j++){JSONObject cell=cells.getJSONObject(j);String address=cell.getString("address");Cell key=new Cell(name,address);if(originalCells.put(key,cell)!=null)throw new SecurityException("original worksheet cell repeated");
                JSONObject row=rows.remove(key);if(row==null)continue;JSONObject origin=row.getJSONObject("originalCell");if(!part.equals(origin.opt("partSha256"))||!same(cell.get("formula"),row.get("actualOriginalFormula"))||!same(cell.get("value"),row.get("originalCachedValue"))||!cell.getString("kind").equals(origin.opt("actualOriginalCellKind")))throw new SecurityException("native formula derivation original cell changed");found.computeIfAbsent(name,k->new HashMap<>()).put(address,row);}
        }
        for(var sheet:found.values())for(JSONObject row:sheet.values()){JSONArray deps=row.getJSONArray("directOriginalDependencies");for(int i=0;i<deps.length();i++){JSONObject dep=deps.getJSONObject(i);Cell key=coordinate(dep);JSONObject actual=originalCells.get(key);String part=partPins.get(key.sheet());if(part==null||!part.equals(dep.opt("partSha256"))||!Boolean.valueOf(actual!=null).equals(dep.opt("originalCellPresent")))throw new SecurityException("native formula dependency original identity changed");
                if(actual!=null){Object formula=actual.get("formula");Object pin=formula instanceof String text?NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8)):JSONObject.NULL;if(!actual.getString("kind").equals(dep.opt("actualOriginalCellKind"))||!same(pin,dep.get("actualOriginalFormulaSha256"))||!same(formula==JSONObject.NULL?actual.get("value"):JSONObject.NULL,dep.get("actualOriginalNonformulaValue")))throw new SecurityException("native formula dependency original value changed");}
            }}
        if(!rows.isEmpty())throw new SecurityException("native formula derivation absent from original worksheet model");return found;
    }
    static void validateAnalysis(JSONObject result)throws Exception{
        JSONArray witnesses=result.getJSONArray("observationWitnesses");if(witnesses.length()<1)throw new SecurityException("no exact workbook analysis witnesses");
        boolean formula=Boolean.TRUE.equals(result.opt("formulaExecutionEstablished"));if(!formula&&!Boolean.FALSE.equals(result.opt("formulaExecutionEstablished")))throw new SecurityException("unknown formula result status");
        Map<Cell,JSONObject> rows=formula?graph(result.getJSONObject("nativeFormulaDependencyGraph")):Map.of();boolean used=false;
        for(int i=0;i<witnesses.length();i++){JSONObject witness=witnesses.getJSONObject(i),source=witness.getJSONObject("originalCellOrRowEvidence");if(!NexusLibraryProtocol.sha(source.optString("partSha256"))||source.optString("sheet").isBlank())throw new SecurityException("invalid original workbook witness");
            if(!"native-derived-formula-cell".equals(source.opt("kind"))){if(!source.has("value"))throw new SecurityException("invalid original workbook value witness");continue;}
            if(!formula)throw new SecurityException("derived formula witness misclassified");used=true;
            JSONObject c=source.getJSONObject("sourceCell");Cell key=new Cell(source.getString("sheet"),c.getString("address"));JSONObject row=rows.get(key),declared=source.optJSONObject("actualNativeFormulaDerivation");if(declared==null)declared=c.optJSONObject("nativeFormulaDerivation");
            if(row==null||declared==null||!"derived".equals(row.opt("state"))||!source.getString("partSha256").equals(row.getJSONObject("originalCell").opt("partSha256"))||!same(row,declared)||!same(row.get("actualOriginalFormula"),c.has("actualOriginalFormula")?c.get("actualOriginalFormula"):c.get("formula"))||!same(row.get("derivedValue"),witness.get("observedValue"))||source.has("value")&&!same(row.get("derivedValue"),source.get("value")))throw new SecurityException("exact native formula result witness changed");
        }
        if(formula!=used)throw new SecurityException("no native formula result witness");
    }
}
