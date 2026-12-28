package __GENERATED_PACKAGE__;

import android.content.*;
import android.database.Cursor;
import android.database.sqlite.*;
import java.util.*;

/** One atomic DB transaction for source state, exact command receipt and
 * background completion. No external storage, no initial domain defaults. */
final class StateStore extends SQLiteOpenHelper {
    final AppModel model;
    StateStore(Context c,AppModel model){super(c,"original-state.db",null,1);this.model=model;}
    @Override public void onCreate(SQLiteDatabase db){
        db.execSQL("CREATE TABLE state (singleton INTEGER PRIMARY KEY CHECK(singleton=1), body TEXT NOT NULL)");
        db.execSQL("CREATE TABLE jobs (seq INTEGER PRIMARY KEY AUTOINCREMENT, command_id TEXT UNIQUE NOT NULL, body TEXT NOT NULL, state_pin TEXT, result TEXT, error TEXT, status TEXT NOT NULL)");
    }
    @Override public void onUpgrade(SQLiteDatabase d,int a,int b){throw new IllegalStateException("Original database migration not derivable");}
    @Override public void onConfigure(SQLiteDatabase db){super.onConfigure(db);db.execSQL("PRAGMA synchronous=FULL");}
    Map<String,Object> load(SQLiteDatabase db)throws Exception{try(Cursor c=db.rawQuery("SELECT body FROM state WHERE singleton=1",null)){return c.moveToFirst()?AppModel.record(AppModel.parse(c.getString(0))):null;}}
    Map<String,Object> snapshot()throws Exception{return load(getReadableDatabase());}
    Map<String,Object> initialize(Object initial)throws Exception{
        SQLiteDatabase db=getWritableDatabase();db.beginTransaction();try{
            if(load(db)!=null)throw new IllegalStateException("Original state already initialized");
            Map<String,Object> state=model.initial(initial);ContentValues row=new ContentValues();row.put("singleton",1);row.put("body",AppModel.encode(state));db.insertOrThrow("state",null,row);db.setTransactionSuccessful();return state;
        }finally{db.endTransaction();}
    }
    Map<String,Object> apply(SQLiteDatabase db,Map<String,Object> cmd,String selectedPin)throws Exception{
        Map<String,Object> prior=load(db);if(prior==null)throw new IllegalStateException("Complete original initial state first");
        boolean repeated=AppModel.array(prior.get("receipts")).stream().map(AppModel::record).anyMatch(r->r.get("id").equals(cmd.get("id")));
        if(!repeated&&selectedPin!=null&&!selectedPin.equals(AppModel.pin(prior)))return AppModel.map("state",prior,"status","selected-state-conflict","revision",AppModel.revision(prior),"result",null,"error","Selected record is no longer current.");
        Map<String,Object> response=model.solve(prior,cmd);
        if("committed".equals(response.get("status"))){
            ContentValues row=new ContentValues();row.put("body",AppModel.encode(response.get("state")));if(db.update("state",row,"singleton=1",null)!=1)throw new IllegalStateException("Original state row lost");
        }return response;
    }
    Map<String,Object> execute(Map<String,Object> cmd,String selectedPin)throws Exception{
        SQLiteDatabase db=getWritableDatabase();db.beginTransaction();try{Map<String,Object> reply=apply(db,cmd,selectedPin);if(Thread.currentThread().isInterrupted())throw new InterruptedException();db.setTransactionSuccessful();return reply;}finally{db.endTransaction();}
    }
    long enqueue(Map<String,Object> cmd,String selectedPin)throws Exception{
        if(!AppModel.matches(model.inputShape.getJSONObject("fields").getJSONObject("command"),cmd)||((String)cmd.get("id")).isEmpty())throw new IllegalArgumentException("Invalid original queued command");
        SQLiteDatabase db=getWritableDatabase();db.beginTransaction();try{
            if(load(db)==null)throw new IllegalStateException("Complete original initial state first");
            String id=(String)cmd.get("id");String body=AppModel.encode(cmd);
            try(Cursor c=db.rawQuery("SELECT seq,body,state_pin FROM jobs WHERE command_id=?",new String[]{id})){if(c.moveToFirst()){
                if(!AppModel.same(AppModel.parse(c.getString(1)),cmd)||selectedPin!=null&&!Objects.equals(selectedPin,c.isNull(2)?null:c.getString(2)))throw new IllegalArgumentException("Original queued command identity conflict");
                long seq=c.getLong(0);db.setTransactionSuccessful();return seq;
            }}
            ContentValues row=new ContentValues();row.put("command_id",id);row.put("body",body);if(selectedPin!=null)row.put("state_pin",selectedPin);row.put("status","pending");
            long seq=db.insertOrThrow("jobs",null,row);db.setTransactionSuccessful();return seq;
        }finally{db.endTransaction();}
    }
    boolean processOne()throws Exception{
        SQLiteDatabase db=getWritableDatabase();db.beginTransaction();try{
            long seq;Map<String,Object> cmd;String pin;
            try(Cursor c=db.rawQuery("SELECT seq,body,state_pin,status FROM jobs WHERE status IN ('pending','failed') ORDER BY seq LIMIT 1",null)){if(!c.moveToFirst()||"failed".equals(c.getString(3))){db.setTransactionSuccessful();return false;}seq=c.getLong(0);cmd=AppModel.record(AppModel.parse(c.getString(1)));pin=c.isNull(2)?null:c.getString(2);}
            // Domain transition + queue result committed together. Actual
            // source exceptions propagate and rollback before job recording.
            Map<String,Object> reply=apply(db,cmd,pin);
            if(Thread.currentThread().isInterrupted())throw new InterruptedException();
            ContentValues row=new ContentValues();row.put("status","completed");row.put("result",AppModel.encode(reply));if(db.update("jobs",row,"seq=?",new String[]{String.valueOf(seq)})!=1)throw new IllegalStateException("Original job record lost");
            db.setTransactionSuccessful();return true;
        }finally{db.endTransaction();}
    }
    // A runtime error is distinct from a native rejected command. Do not
    // skip or mark it complete automatically: explicit retry/review needed.
    List<Map<String,Object>> jobs()throws Exception{List<Map<String,Object>> out=new ArrayList<>();try(Cursor c=getReadableDatabase().rawQuery("SELECT seq,command_id,body,status,result,error FROM jobs ORDER BY seq DESC",null)){while(c.moveToNext())out.add(AppModel.map("seq",c.getLong(0),"commandId",c.getString(1),"command",AppModel.parse(c.getString(2)),"status",c.getString(3),"result",c.isNull(4)?null:AppModel.parse(c.getString(4)),"error",c.isNull(5)?null:c.getString(5)));}return out;}
    void retry(long seq){SQLiteDatabase db=getWritableDatabase();db.beginTransaction();try{ContentValues row=new ContentValues();row.put("status","pending");row.putNull("error");if(db.update("jobs",row,"seq=? AND status='failed'",new String[]{String.valueOf(seq)})!=1)throw new IllegalStateException("Original failed queue command no longer available");db.setTransactionSuccessful();}finally{db.endTransaction();}}
    void rememberFailure(String failure){SQLiteDatabase db=getWritableDatabase();db.beginTransaction();try{
        try(Cursor c=db.rawQuery("SELECT seq FROM jobs WHERE status='pending' ORDER BY seq LIMIT 1",null)){if(c.moveToFirst()){ContentValues r=new ContentValues();r.put("error",failure);r.put("status","failed");db.update("jobs",r,"seq=?",new String[]{String.valueOf(c.getLong(0))});}}
        db.setTransactionSuccessful();
    }finally{db.endTransaction();}}
}
