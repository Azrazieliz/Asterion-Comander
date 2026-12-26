package __PACKAGE__;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Bundle;
import android.widget.EditText;
import android.widget.LinearLayout;
import org.json.JSONObject;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.BiConsumer;

/** The generated product has separate original entity directories, details,
 * workflow-specific action screens, active/history/temporal views and local
 * persistence. Navigation invokes emitted original Java methods directly. */
public final class MainActivity extends Activity {
    private static final String PRODUCT=__TITLE__;
    private static final LedgerUi.Palette PALETTE=new LedgerUi.Palette(__PALETTE__);
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private LedgerRepository repository;private LedgerUi ui;private long generation=0;private boolean alive=true;private String notice="";private Runnable back;
    private JSONObject actualMeasuredLayout=new JSONObject();
    interface Action<T>{T call()throws Exception;}
    @Override protected void onCreate(Bundle saved){super.onCreate(saved);repository=new LedgerRepository(this);getWindow().setStatusBarColor(PALETTE.bg);getWindow().setNavigationBarColor(PALETTE.bg);home();}
    @Override protected void onDestroy(){alive=false;generation++;worker.execute(()->{if(repository!=null)repository.close();});worker.shutdown();super.onDestroy();}
    @Override public void onBackPressed(){if(back!=null)back.run();else super.onBackPressed();}
    private LedgerUi screen(String title,String subtitle,Runnable backAction){generation++;back=backAction;ui=new LedgerUi(this,PALETTE,title,subtitle,backAction);ui.message(notice);notice="";return ui;}
    private void measure(LedgerUi view){view.observe(value->{if(alive&&ui==view)actualMeasuredLayout=value;});}
    public JSONObject measuredLayout(){return actualMeasuredLayout;}
    private <T>void page(String title,String subtitle,Runnable backAction,Action<T> read,BiConsumer<LedgerUi,T> present){LedgerUi view=screen(title,subtitle,backAction);long token=generation;worker.execute(()->{try{T value=read.call();runOnUiThread(()->{if(!alive||token!=generation)return;present.accept(view,value);measure(view);});}catch(Exception e){runOnUiThread(()->{if(!alive||token!=generation)return;view.message(message(e));measure(view);});}});}
    private static String message(Exception e){String m=e.getMessage();return m==null||m.isBlank()?"The original operation could not complete.":m;}
    private void change(Action<?> action,Runnable next){long token=generation;worker.execute(()->{try{action.call();runOnUiThread(()->{if(!alive||token!=generation)return;notice="Saved to the local original workflow.";next.run();});}catch(Exception e){runOnUiThread(()->{if(alive&&token==generation)ui.message(message(e));});}});}
    private void home(){LedgerUi view=screen(PRODUCT,"Records, active workflows and retained history",null);__HOME_NAVIGATION__ measure(view);}
    __SOURCE_SCENES__
}
