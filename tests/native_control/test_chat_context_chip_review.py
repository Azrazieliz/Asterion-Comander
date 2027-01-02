'''Production source chip routing with inert storage and Android controls.'''
from pathlib import Path
import shutil
import subprocess
import pytest


def test_chat_context_chip_review(tmp_path):
    base=Path(__file__).resolve().parents[2]
    activity=(base/'android/app/src/main/java/com/asterion/control/AssistantActivity.java').read_text()
    assert 'selectedDocument.setSingleLine(true)' in activity
    assert 'Review attached context: ' in activity
    method=activity[activity.index('    private void bindDraftSource('):activity.index('    private void changeProject()')]
    action=activity[activity.index('    private static final class TurnAction'):activity.index('    private void addMessageOverflow(')]
    javac,java=shutil.which('javac'),shutil.which('java')
    if not javac or not java:pytest.skip('JDK unavailable')
    source=tmp_path/'ChatChip.java'
    source.write_text(r'''
import java.util.*;
import java.util.function.*;
class ChatChip {
    static class View {
        static final int VISIBLE=0,GONE=8;
        int visibility;
        String text="",desc="";
        Consumer<View> click;
        void setVisibility(int value){visibility=value;}
        void setText(String value){text=value;}
        void setContentDescription(String value){desc=value;}
        void setOnClickListener(Consumer<View> value){click=value;}
        Runnable tap(){Consumer<View> original=click;return ()->original.accept(this);}
    }
    static class AssistantResearchSelection {List<String> ids=List.of("a","b");}
    static class AssistantProjectSelection {
        final String label;final List<WorkRef> work;
        AssistantProjectSelection(String label,WorkRef... work){this.label=label;this.work=List.of(work);}
        String summary(){return label;}
        AssistantProjectSelection withoutNativeModel(){return label.isEmpty()?null:this;}
        record WorkRef(String name,boolean modelSelected){}
    }
    static class AssistantConversation {
        record Review(AssistantConversation owner,long revision){}
        String pendingSourceId="",pendingSourceName="",project="Original",draft="draft data";
        AssistantResearchSelection researchSelection;
        AssistantProjectSelection pendingReviewedSources,pinnedReviewedSources;
        AssistantProjectSelection.WorkRef selectedNativeModel;
        Object savedReviewedContinuation;
        long revision;
        Review review(){return new Review(this,revision);}
        void pinReviewedSources(){pinnedReviewedSources=pendingReviewedSources;}
    }
    static class SourceIntake {boolean active;boolean active(){return active;}}
    static class AlertDialog {
        static class Builder {
            ChatChip host;
            Builder(ChatChip host){this.host=host;}
            Builder setTitle(String s){return this;}
            Builder setMessage(String s){return this;}
            Builder setNegativeButton(String s,BiConsumer<Object,Integer> cb){return this;}
            Builder setPositiveButton(String s,BiConsumer<Object,Integer> cb){host.confirm=()->cb.accept(null,0);return this;}
            Builder setItems(String[] labels,BiConsumer<Object,Integer> cb){
                host.menu=new LinkedHashMap<>();
                for(int i=0;i<labels.length;i++){int index=i;host.menu.put(labels[i],()->cb.accept(null,index));}return this;
            }
            void show(){}
        }
    }
    AssistantConversation conversation=new AssistantConversation();
    final ChatChip session=this;
    final View selectedDocument=new View();
    final SourceIntake sourceIntake=new SourceIntake();
    Map<String,Runnable> menu=new LinkedHashMap<>();
    Runnable confirm;
    String persistenceIssue="",status="";
    boolean alive=true,busy,fail;
    int saves,changed,reviewProject,reviewBrowser,clearContext;
    boolean idle(){return !busy;}
    boolean managementCurrent(AssistantConversation.Review rev){return alive&&idle()&&rev.owner()==conversation&&rev.revision()==conversation.revision;}
    void notice(String notice){}
    void save(ChatChip host){saves++;persistenceIssue=fail?"failure":"";}
    void clearReviewedContext(AssistantConversation owner){clearContext++;}
    void changed(){changed++;bindDraftSource(conversation);}
    void showUnifiedObjectiveContext(String scope){if(!"Original".equals(scope))throw new AssertionError();reviewProject++;}
    void reviewSelectedResearch(AssistantConversation owner){if(owner!=conversation)throw new AssertionError();reviewBrowser++;}
''' + action+method+r'''
    void expect(boolean v){if(!v)throw new AssertionError();}
    void choose(String prefix){Runnable option=menu.entrySet().stream().filter(e->e.getKey().startsWith(prefix)).findFirst().orElseThrow().getValue();menu.clear();option.run();}
    void detach(String prefix){selectedDocument.tap().run();choose(prefix);expect(confirm!=null);confirm.run();confirm=null;}
    void run(){
        AssistantConversation c=conversation;
        AssistantResearchSelection captures=new AssistantResearchSelection();
        AssistantProjectSelection pending=new AssistantProjectSelection("3 reviewed sources");
        AssistantProjectSelection pinned=new AssistantProjectSelection("2 retained work results");
        AssistantProjectSelection.WorkRef model=new AssistantProjectSelection.WorkRef("Native model",true);
        Object continuation=new Object();
        c.pendingSourceId="a";c.pendingSourceName="Detailed document";c.pendingReviewedSources=pending;c.pinnedReviewedSources=pinned;
        c.selectedNativeModel=model;c.researchSelection=captures;c.savedReviewedContinuation=continuation;
        bindDraftSource(c);
        expect(selectedDocument.visibility==View.VISIBLE&&selectedDocument.text.equals("Context · Project context + 2 browser captures  ›"));
        expect(selectedDocument.desc.contains("Detailed document")&&selectedDocument.desc.contains("Pinned:")&&selectedDocument.desc.contains("Native model"));
        Runnable first=selectedDocument.tap();first.run();
        expect(saves==0&&confirm==null&&menu.size()==5);
        choose("Review project context");expect(reviewProject==1&&saves==0);
        first.run();choose("Review 2 selected");expect(reviewBrowser==1&&saves==0);
        first.run();choose("Detach project context");expect(confirm!=null);Runnable stale=confirm;confirm=null;
        c.revision++;stale.run();expect(saves==0&&c.pendingReviewedSources==pending&&c.researchSelection==captures);
        bindDraftSource(c);fail=true;detach("Detach project context");
        expect(saves==1&&c.pendingReviewedSources==pending&&c.pinnedReviewedSources==pinned&&c.selectedNativeModel==model&&c.savedReviewedContinuation==continuation&&c.researchSelection==captures);
        fail=false;detach("Detach project context");
        expect(saves==2&&changed==1&&clearContext==1&&c.pendingReviewedSources==null&&c.pinnedReviewedSources==null&&c.selectedNativeModel==null&&c.pendingSourceId.isEmpty()&&c.researchSelection==captures&&c.savedReviewedContinuation==null);
        expect(c.draft.equals("draft data")&&selectedDocument.text.contains("2 browser captures"));
        first.run();expect(menu.isEmpty()&&saves==2);
        // Browser withdrawal independently preserves the exact project sources.
        c.pendingReviewedSources=pending;c.selectedNativeModel=model;c.savedReviewedContinuation=continuation;
        bindDraftSource(c);detach("Detach browser captures");
        expect(c.researchSelection==null&&c.pendingReviewedSources==pending&&c.selectedNativeModel==model&&c.savedReviewedContinuation==null&&c.draft.equals("draft data"));
        selectedDocument.tap().run();choose("Keep reviewed sources");expect(confirm!=null);
        confirm.run();confirm=null;expect(c.pinnedReviewedSources==pending);
        selectedDocument.tap().run();sourceIntake.active=true;choose("Detach project context");expect(confirm==null&&c.pinnedReviewedSources==pending);
        sourceIntake.active=false;Runnable old=selectedDocument.tap();conversation=new AssistantConversation();old.run();
        expect(menu.isEmpty());
        System.out.println("actual mixed-source context review, separate detach and stale scope routing passed");
    }
    public static void main(String[] args){new ChatChip().run();}
}
''')
    subprocess.run([javac,'-source','17','-target','17',str(source)],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'ChatChip'],check=True)
