package __PACKAGE__;

import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteOpenHelper;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;

/** Actual original source schema and typed operation bodies are emitted
 * into this owned repository; this helper provides only Android transaction
 * and cursor infrastructure. No operation/action interpreter. */
final class LedgerRepository extends SQLiteOpenHelper {
    static final class EntityRow {
        final String id,label;
        EntityRow(String id,String label){this.id=id;this.label=label;}
        String title(){return label.isBlank()?id:label;}
    }
    static final class RelationRow {
        final long id,opened;final Long closed,due;final String resourceId,resourceLabel,participantId,participantLabel;
        RelationRow(Cursor c){id=c.getLong(0);resourceId=c.getString(1);resourceLabel=c.getString(2);participantId=c.getString(3);participantLabel=c.getString(4);opened=c.getLong(5);closed=c.isNull(6)?null:c.getLong(6);due=c.isNull(7)?null:c.getLong(7);}
        String resourceTitle(){return resourceLabel.isBlank()?resourceId:resourceLabel;}
        String participantTitle(){return participantLabel.isBlank()?participantId:participantLabel;}
        String status(){return closed==null?"Active":"Closed";}
    }
    LedgerRepository(Context c){super(c,"original_lifecycle.sqlite3",null,1);}
    @Override public void onConfigure(SQLiteDatabase db){db.setForeignKeyConstraintsEnabled(true);}
    @Override public void onCreate(SQLiteDatabase db){__SCHEMA__}
    @Override public void onUpgrade(SQLiteDatabase db,int before,int after){throw new IllegalStateException("No original migration contract established; existing data preserved.");}
    interface Change<T>{T run(SQLiteDatabase db)throws Exception;}
    private <T>T transaction(Change<T> operation)throws Exception{SQLiteDatabase db=getWritableDatabase();db.beginTransaction();try{T out=operation.run(db);db.setTransactionSuccessful();return out;}finally{db.endTransaction();}}
    private static String identity(String text){if(text==null||text.trim().isEmpty()||text.length()>256)throw new IllegalArgumentException("Enter a nonempty identifier (maximum 256 characters).");return text.trim();}
    private static String label(String text){if(text==null||text.length()>1024)throw new IllegalArgumentException("Enter a valid label.");return text.trim();}
    static long timestamp(String raw){try{return raw==null||raw.isBlank()?System.currentTimeMillis():Instant.parse(raw.trim()).toEpochMilli();}catch(Exception e){throw new IllegalArgumentException("Enter a UTC ISO timestamp, for example 2031-02-04T08:00:00Z.");}}
    static String showTime(long time){return Instant.ofEpochMilli(time).toString();}
    private static void requireRecord(SQLiteDatabase db,String table,String id,String kind){try(Cursor c=db.rawQuery("SELECT 1 FROM "+table+" WHERE id=?",new String[]{id})){if(!c.moveToFirst())throw new IllegalArgumentException("Unknown "+kind+" identifier.");}}
    private static List<EntityRow> readEntities(SQLiteDatabase db,String sql,String[] args){ArrayList<EntityRow> rows=new ArrayList<>();try(Cursor c=db.rawQuery(sql,args)){while(c.moveToNext())rows.add(new EntityRow(c.getString(0),c.getString(1)));}return rows;}
    private static List<RelationRow> readRelations(SQLiteDatabase db,String sql,String[] args){ArrayList<RelationRow> rows=new ArrayList<>();try(Cursor c=db.rawQuery(sql,args)){while(c.moveToNext())rows.add(new RelationRow(c));}return rows;}
    private static RelationRow oneRelation(SQLiteDatabase db,String sql,String[] args){List<RelationRow> rows=readRelations(db,sql,args);if(rows.size()!=1)throw new IllegalStateException("Expected exactly one original relation.");return rows.get(0);}
    __SOURCE_METHODS__
}
