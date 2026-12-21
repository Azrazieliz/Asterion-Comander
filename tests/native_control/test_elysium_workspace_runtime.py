"""Run the foreground Elysium workspace binding against deterministic platform doubles."""
from pathlib import Path
import shutil
import subprocess

import pytest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java"


def test_workspace_reopens_native_runtime_after_transient_bootstrap_failure(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK is required")
    source = SRC.read_text(encoding="utf-8")
    start = source[source.index("    @Override protected void onStart()"):source.index("    @Override protected void onResume()")]
    stop = source[source.index("    @Override protected void onStop()"):source.index("        closeDependencies();")]
    harness = tmp_path / "ElysiumWorkspaceRuntimeHost.java"
    harness.write_text(r"""class Activity {
    protected void onStart(){}
    protected void onStop(){}
}
public final class ElysiumWorkspaceRuntimeHost extends Activity {
    static final String RUNTIME_OPEN_ERROR="Cognitive state could not be opened. Existing Control operations remain available.";
    private static final class ControlCognitionRuntime{
        private static int opens;
        private static boolean fail;
        private static final ControlCognitionRuntime shared=new ControlCognitionRuntime();
        int attaches,detaches;
        Runnable listener;
        static ControlCognitionRuntime get(Activity context){
            opens++;
            if(fail)throw new IllegalStateException("temporary unavailable store");
            return shared;
        }
        void attach(){attaches++;}
        void detach(){detaches++;}
        void addObserver(Runnable next){require(listener==null,"duplicate observer");listener=next;}
        void removeObserver(Runnable old){require(listener==old,"remove wrong observer");listener=null;}
    }
    boolean alive=true,started,observing,memorySearchPending;
    ControlCognitionRuntime runtime;
    long pendingForeground=-1;
    final java.util.concurrent.atomic.AtomicLong refreshEpoch=new java.util.concurrent.atomic.AtomicLong();
    final Runnable observer=()->{};
    final java.util.ArrayDeque<Runnable> callbacks=new java.util.ArrayDeque<>();
    final class Handler{void post(Runnable work){callbacks.add(work);}}
    final Handler ui=new Handler();
    static final class Body {int getChildCount(){return 0;}}
    final Body body=new Body();
    static final class Lifecycle{
        void start(){}void stop(){}
    }
    final Lifecycle characters=new Lifecycle(),observation=new Lifecycle();
    static final class Notice{
        String text="";
        CharSequence getText(){return text;}
    }
    final Notice notice=new Notice();
    int reads,unknown;
    void renderBody(){}void bindPresence(){}
    void bindNativeStatus(){unknown++;}
    void refresh(){reads++;}
    void showNotice(String message){notice.text=message;}
    void syncCharacterHero(){}void rememberMemoryDraft(){}
""" + start + stop + r"""    }
    void drain(){while(!callbacks.isEmpty())callbacks.remove().run();}
    static void require(boolean passed,String detail){if(!passed)throw new AssertionError(detail);}
    public static void main(String[] args){
        var host=new ElysiumWorkspaceRuntimeHost();
        var shared=ControlCognitionRuntime.shared;
        ControlCognitionRuntime.fail=true;
        host.notice.text=RUNTIME_OPEN_ERROR;
        host.onStart();
        require(host.runtime==null&&host.unknown==1&&RUNTIME_OPEN_ERROR.equals(host.notice.text)&&
            host.reads==0&&shared.attaches==0,
            "unavailable startup should stay honest and must not attach an unusable runtime");
        host.onStop();

        int failedOpens=ControlCognitionRuntime.opens;
        // Re-enter the very same workspace (for example via the overlay's single-top Intent).
        ControlCognitionRuntime.fail=false;
        host.onStart();
        require(host.runtime==shared&&ControlCognitionRuntime.opens==failedOpens+1&&host.notice.text.isEmpty()&&
            shared.attaches==1&&shared.listener==host.observer&&host.reads==0,
            "returning workspace must attach the restored shared runtime and clear its own startup error");
        host.onStop();
        host.drain();
        require(host.reads==0&&shared.detaches==1&&shared.listener==null,
            "stopping before the queued snapshot must release the observer and forgo rendering");
        host.onStart();
        host.drain();
        require(host.reads==1&&ControlCognitionRuntime.opens==failedOpens+1&&shared.attaches==2,
            "ordinary return reuses the healthy runtime once and refreshes real state");
        host.onStop();

        var other=new ElysiumWorkspaceRuntimeHost();
        other.notice.text="Independent character warning";
        other.onStart();
        require("Independent character warning".equals(other.notice.text),"keep unrelated owner-facing notices");
        other.onStop();
    }
}
""", encoding="utf-8")
    subprocess.run([javac, "-d", tmp_path, harness], check=True, timeout=30)
    subprocess.run([java, "-cp", tmp_path, "ElysiumWorkspaceRuntimeHost"], check=True, timeout=30)
