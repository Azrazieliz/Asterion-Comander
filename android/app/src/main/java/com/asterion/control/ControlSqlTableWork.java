package com.asterion.control;

import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteStatement;
import android.os.CancellationSignal;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

/** Actual standard SQLite execution over a single exact retained CSV
 * revision. The database is ephemeral; only the selected source and query
 * enter it. It is query-only after import and closes before returning output. */
final class ControlSqlTableWork {
    static JSONObject scope(ControlCognitiveStore store,String project,JSONObject selected)throws Exception{
        JSONObject scope=ControlDocumentObjectiveWork.scope(store,selected,project);
        return new JSONObject().put("source",scope).put("bytes",store.reviewedProjectSourceUtf8Extent(scope));
    }
    static void current(ControlCognitiveStore store,JSONObject scoped)throws Exception{
        if(!ControlDocumentObjectiveWork.current(store,scoped.getJSONObject("source")))throw new SecurityException("Original project source changed");
    }
    static JSONObject execute(ControlCognitiveStore store,JSONObject scoped,String sql,CancellationSignal stop)throws Exception{
        ControlSqlTable.query(sql);current(store,scoped);JSONObject scope=scoped.getJSONObject("source");stop.throwIfCanceled();
        long bytes=scoped.getLong("bytes");ProjectSourceText.admitWholeSource(bytes);
        if(bytes>ProjectSourceText.availableHeap()/16)throw new ProjectSourceText.ResourceLimit("Original CSV exceeds the current transient SQL admission budget");
        JSONObject snapshot=store.sourceSnapshot(scope.getString("sourceRoot"));if(snapshot==null)throw new SecurityException("Original source withdrawn");
        String original=snapshot.getString("text");byte[] exact=original.getBytes(StandardCharsets.UTF_8);
        try{if(exact.length!=bytes||!scope.getString("sourceRevision").equals(snapshot.opt("revision"))||!scope.getString("sourceSha256").equals(snapshot.opt("sha256"))||!scope.getString("sourceSha256").equals(NexusLibraryProtocol.hash(exact)))throw new SecurityException("Original CSV identity changed");}
        finally{java.util.Arrays.fill(exact,(byte)0);}
        stop.throwIfCanceled();long budget=ProjectSourceText.availableHeap()/8;if(budget<65536)throw new ProjectSourceText.ResourceLimit("Insufficient current result memory");
        JSONArray rows=new JSONArray();List<String> columns;
        long sourceRows=0;boolean complete=true;long resultCost=0;
        try(SQLiteDatabase db=SQLiteDatabase.create(null)){
            db.execSQL("PRAGMA temp_store=MEMORY");
            // Constrain the actual imported database pages within a share of
            // currently available process heap; no process-global pragma.
            long pageSize;
            try(Cursor size=db.rawQuery("PRAGMA page_size",null)){if(!size.moveToFirst()||(pageSize=size.getLong(0))<=0)throw new SecurityException("SQLite page extent unavailable");}
            long pageBudget=Math.max(1,ProjectSourceText.availableHeap()/4/pageSize);
            try(Cursor limit=db.rawQuery("PRAGMA max_page_count="+pageBudget,null)){if(!limit.moveToFirst()||limit.getLong(0)>pageBudget)throw new ProjectSourceText.ResourceLimit("Transient SQLite page grant unavailable");}
            List<List<String>> header=new ArrayList<>();final SQLiteStatement[] statement={null};final long[] count={0};
            db.beginTransaction();try{
                ControlSqlTable.records(original,stop::throwIfCanceled,cells->{
                    if(header.isEmpty()){List<String> h=ControlSqlTable.headers(cells);header.add(h);db.execSQL(ControlSqlTable.create(h));statement[0]=db.compileStatement(ControlSqlTable.insert(h));return;}
                    if(cells.size()!=header.get(0).size())throw new IllegalArgumentException("Original CSV row "+(count[0]+2)+" is not rectangular");
                    stop.throwIfCanceled();SQLiteStatement insert=statement[0];insert.clearBindings();for(int i=0;i<cells.size();i++)insert.bindString(i+1,cells.get(i));insert.executeInsert();count[0]++;
                });
                if(header.isEmpty())throw new IllegalArgumentException("Original CSV contains no header");db.setTransactionSuccessful();
            }finally{if(statement[0]!=null)statement[0].close();db.endTransaction();}
            sourceRows=count[0];db.execSQL("PRAGMA query_only=ON");
            try(Cursor state=db.rawQuery("PRAGMA query_only",null)){if(!state.moveToFirst()||state.getInt(0)!=1)throw new SecurityException("Read-only database could not be established");}
            try(Cursor cursor=db.rawQuery(sql,null,stop)){
                columns=List.of(cursor.getColumnNames());resultCost=String.join("",columns).length()*4L;
                while(cursor.moveToNext()){
                    stop.throwIfCanceled();JSONArray row=new JSONArray();
                    for(int i=0;i<columns.size();i++){
                        switch(cursor.getType(i)){
                            case Cursor.FIELD_TYPE_NULL->row.put(JSONObject.NULL);
                            case Cursor.FIELD_TYPE_INTEGER->row.put(cursor.getLong(i));
                            case Cursor.FIELD_TYPE_FLOAT->{double v=cursor.getDouble(i);if(!Double.isFinite(v))throw new IllegalArgumentException("Nonfinite SQL result");row.put(v);}
                            case Cursor.FIELD_TYPE_STRING->row.put(cursor.getString(i));
                            case Cursor.FIELD_TYPE_BLOB->row.put(new JSONObject().put("blobBase64",java.util.Base64.getEncoder().encodeToString(cursor.getBlob(i))));
                            default->throw new IllegalStateException("Unknown SQLite column kind");
                        }
                    }
                    long cost=64L+row.toString().length()*4L;if(cost>budget-resultCost){complete=false;break;}rows.put(row);resultCost+=cost;
                }
            }
        }
        stop.throwIfCanceled();current(store,scoped);
        return new JSONObject().put("schema","asterion.control.owner-reviewed-sql-query/1").put("sourceRoot",scope.getString("sourceRoot")).put("sourceRevision",scope.getString("sourceRevision")).put("sourceSha256",scope.getString("sourceSha256")).put("originalQuery",sql).put("actualOriginalTableRows",sourceRows)
            .put("columns",new JSONArray(columns)).put("rows",rows).put("actualReturnedRows",rows.length()).put("completeResult",complete).put("originalCellsImportedAsText",true).put("externalEffectsAuthorized",false);
    }
    static byte[] csv(JSONObject result)throws Exception{
        if(!"asterion.control.owner-reviewed-sql-query/1".equals(result.opt("schema")))throw new SecurityException("Not an exact SQL result");
        StringBuilder out=new StringBuilder();JSONArray columns=result.getJSONArray("columns"),rows=result.getJSONArray("rows");List<String> header=new ArrayList<>();for(int i=0;i<columns.length();i++)header.add(columns.getString(i));ControlSqlTable.csvRow(out,header);
        for(int i=0;i<rows.length();i++){JSONArray row=rows.getJSONArray(i);if(row.length()!=header.size())throw new IllegalArgumentException("SQL result shape changed");List<String> cells=new ArrayList<>();
            for(int j=0;j<row.length();j++){Object value=row.get(j);cells.add(value==JSONObject.NULL?null:value instanceof JSONObject object?object.getString("blobBase64"):value.toString());}ControlSqlTable.csvRow(out,cells);}
        return out.toString().getBytes(StandardCharsets.UTF_8);
    }
}
