package com.asterion.control;

import android.accessibilityservice.AccessibilityService;
import android.accessibilityservice.GestureDescription;
import android.accessibilityservice.InputMethod;
import android.os.Build;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.SurroundingText;
import android.view.KeyEvent;
import android.util.DisplayMetrics;
import android.view.accessibility.AccessibilityWindowInfo;
import java.util.List;
import android.graphics.Path;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityNodeInfo;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

public final class ControlAccessibilityService extends AccessibilityService {
  public static volatile ControlAccessibilityService active;
  private final Handler main = new Handler(Looper.getMainLooper());
  @Override protected void onServiceConnected() { super.onServiceConnected(); active = this; }
  @Override public InputMethod onCreateInputMethod(){return new InputMethod(this);}
  /** Android 13+ native input connection is available even when ChatGPT's
   * Compose view does not export a text-editable AccessibilityNodeInfo. */
  private InputMethod.AccessibilityInputConnection chatKeyboard(){
    if(Build.VERSION.SDK_INT<33)return null;
    AccessibilityNodeInfo root=getRootInActiveWindow();
    if(root==null||root.getPackageName()==null||
        !"com.openai.chatgpt".contentEquals(root.getPackageName()))return null;
    InputMethod ime=getInputMethod();
    if(ime==null||!ime.getCurrentInputStarted())return null;
    EditorInfo editor=ime.getCurrentInputEditorInfo();
    if(editor==null||!"com.openai.chatgpt".equals(editor.packageName))return null;
    if((editor.inputType & 0x0000000f)==0x00000001 &&
        (editor.inputType & 0x000000f0)==0x00000080)return null; // password
    return ime.getCurrentInputConnection();
  }
  private String inputText(InputMethod.AccessibilityInputConnection input){
    if(input==null)return null;
    SurroundingText text=input.getSurroundingText(12000,12000,0);
    return text==null||text.getText()==null?null:text.getText().toString();
  }
  /** Visible ChatGPT composer action: tap its blue send arrow, just above
   * the software keyboard. Uses REAL Accessibility gestures, not an invented
   * keyboard Send key. The owner's draft is never silently replaced. */
  private boolean tapVisibleBlueArrow(GestureResultCallback callback){
    AccessibilityNodeInfo root=getRootInActiveWindow();
    if(root==null||root.getPackageName()==null||
        !"com.openai.chatgpt".contentEquals(root.getPackageName()))return false;
    InputMethod ime=getInputMethod();
    if(ime==null||!ime.getCurrentInputStarted()||chatKeyboard()==null)return false;
    DisplayMetrics metrics=getResources().getDisplayMetrics();
    float density=metrics.density;
    Rect keyboard=new Rect();
    boolean found=false;
    List<AccessibilityWindowInfo> windows=getWindows();
    if(windows!=null)for(AccessibilityWindowInfo w:windows){
      if(w==null||w.getType()!=AccessibilityWindowInfo.TYPE_INPUT_METHOD)continue;
      w.getBoundsInScreen(keyboard);
      if(keyboard.top>metrics.heightPixels/3 &&
          keyboard.bottom>=metrics.heightPixels-120*density){found=true;break;}
    }
    if(!found)return false; // No visible keyboard: never tap guessed buttons.
    float x=metrics.widthPixels-39*density;
    float y=keyboard.top-35*density;
    if(y<metrics.heightPixels*0.38f || y>=keyboard.top ||
        x<metrics.widthPixels*0.78f || x>=metrics.widthPixels)return false;
    Path path=new Path();path.moveTo(x,y);
    GestureDescription gesture=new GestureDescription.Builder()
      .addStroke(new GestureDescription.StrokeDescription(path,0,65L)).build();
    return dispatchGesture(gesture,callback,main);
  }
  private void verifyChatSend(String message,JSONObject[] output,CountDownLatch done){
    main.postDelayed(()->{
      try{
        InputMethod.AccessibilityInputConnection input=chatKeyboard();
        String remaining=inputText(input);
        if(message.equals(remaining))
          output[0]=chatOutcome(false,true,
            "Send tap completed but message remains visible; do not replay an uncertain submission");
        else if(remaining==null)
          output[0]=chatOutcome(true,true,
            "Send tap completed; keyboard dismissed normally. Delivery unverified until exact assistant reply.");
        else output[0]=chatOutcome(true,false,
          "Blue Send action cleared draft; await visible ChatGPT reply");
      }catch(Exception e){output[0]=chatOutcome(false,true,
        "ChatGPT send result uncertain: "+e.getClass().getSimpleName());
      }finally{done.countDown();}
    },850L);
  }
  private void sendBlueArrowOrAccessibleButton(String message,
      JSONObject[] output,CountDownLatch done){
    // Owner-required path: actual native Android keyboard -> visible blue Send tap.
    // Do not substitute Accessibility ACTION_CLICK or an IME "send" key.
    boolean requested=tapVisibleBlueArrow(new GestureResultCallback(){
      @Override public void onCompleted(GestureDescription gesture){
        verifyChatSend(message,output,done);
      }
      @Override public void onCancelled(GestureDescription gesture){
        output[0]=chatOutcome(false,true,"Visible blue Send tap cancelled; inspect draft");
        done.countDown();
      }
    });
    if(!requested){output[0]=chatOutcome(false,false,
      "Visible ChatGPT keyboard and blue Send arrow not confirmed; draft preserved");
      done.countDown();}
  }
  private void keyboardChatSend(String message,JSONObject[] output,CountDownLatch done){
    try{
      InputMethod.AccessibilityInputConnection keyboard=chatKeyboard();
      if(keyboard==null){output[0]=chatOutcome(false,false,
        "ChatGPT keyboard not focused; tap message field first");done.countDown();return;}
      String before=inputText(keyboard);
      if(before==null){output[0]=chatOutcome(false,false,
        "ChatGPT keyboard text unavailable; refuse blind injection");done.countDown();return;}
      if(!before.isEmpty()&&!message.equals(before)){
        output[0]=chatOutcome(false,false,
          "Existing user draft preserved; refusing to overwrite");done.countDown();return;}
      if(before.isEmpty())keyboard.commitText(message,1,null);
      // commitText is void; verify the resulting editor contents before tapping.
      main.postDelayed(()->{
        try{
          InputMethod.AccessibilityInputConnection next=chatKeyboard();
          if(next==null||!message.equals(inputText(next))){
            output[0]=chatOutcome(false,true,
              "ChatGPT composer text not verified; no Send tap");done.countDown();return;}
          sendBlueArrowOrAccessibleButton(message,output,done);
        }catch(Exception e){output[0]=chatOutcome(false,true,
          "Keyboard action uncertain: "+e.getClass().getSimpleName());done.countDown();}
      },260L);
    }catch(Exception e){output[0]=chatOutcome(false,false,
      "ChatGPT keyboard unavailable: "+e.getClass().getSimpleName());done.countDown();}
  }
  @Override public void onAccessibilityEvent(AccessibilityEvent e) {
    AppObservation.event(getApplicationContext(),e);
    // Direct voice request: the actual ChatGPT writing bar must be visible.
    // Do not invent a follow-up or dispatch any old checkpoint automatically.
    if(e==null||!"com.openai.chatgpt".contentEquals(
        e.getPackageName()==null?"":e.getPackageName()))return;
    VoiceDialogueService voice=VoiceDialogueService.active;
    if(voice!=null)voice.onChatWindowVisible();
  }
  private AccessibilityNodeInfo findEditable(AccessibilityNodeInfo node, int depth) {
    if (node == null || depth > 24) return null;
    if (node.isEditable() && node.isVisibleToUser() && node.isEnabled()) return node;
    for (int i = 0; i < node.getChildCount(); i++) {
      AccessibilityNodeInfo found = findEditable(node.getChild(i), depth + 1);
      if (found != null) return found;
    }
    return null;
  }
  private AccessibilityNodeInfo findSend(AccessibilityNodeInfo node, int depth) {
    if (node == null || depth > 24) return null;
    CharSequence description = node.getContentDescription(), text = node.getText();
    String name = description != null ? description.toString().trim().toLowerCase(java.util.Locale.ROOT)
        : text == null ? "" : text.toString().trim().toLowerCase(java.util.Locale.ROOT);
    boolean send = name.equals("send") || name.equals("send message")
        || name.equals("send prompt") || name.equals("send a message")
        || name.equals("envoyer") || name.equals("envoyer le message");
    if (send && node.isClickable() && node.isEnabled() && node.isVisibleToUser()) return node;
    for (int i = 0; i < node.getChildCount(); i++) {
      AccessibilityNodeInfo result = findSend(node.getChild(i), depth + 1);
      if (result != null) return result;
    }
    return null;
  }
  /**
   * UI-only ChatGPT handoff. This is not a model call; it consumes normal app usage.
   * A successful Accessibility click is NOT proof that ChatGPT accepted the message.
   */
  private AccessibilityNodeInfo findComposer(AccessibilityNodeInfo root) {
    AccessibilityNodeInfo field=findEditable(root,0);
    if(field==null)return null;
    // Avoid typing into a ChatGPT search field or unrelated top-bar input.
    Rect bounds=new Rect(), screen=new Rect();
    field.getBoundsInScreen(bounds);
    root.getBoundsInScreen(screen);
    if(bounds.isEmpty() || screen.isEmpty() || bounds.centerY()<screen.top+screen.height()/2)
      return null;
    return field;
  }
  /** Safe navigation only. A clicked "New chat" control is NOT proof that
   * the new conversation loaded; the external operator must inspect UI first.
   */
  JSONObject requestNewChat(){
    final CountDownLatch done=new CountDownLatch(1);
    final JSONObject[] result={chatOutcome(false,false,"ChatGPT not ready")};
    main.post(()->{
      try{
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(root==null||root.getPackageName()==null||
            !"com.openai.chatgpt".contentEquals(root.getPackageName())){
          result[0]=chatOutcome(false,false,"ChatGPT must be visible on the phone");
          return;
        }
        AccessibilityNodeInfo editor=findComposer(root);
        if(editor!=null&&editor.getText()!=null&&editor.getText().length()>0){
          result[0]=chatOutcome(false,false,"Existing draft preserved; cannot navigate away");
          return;
        }
        AccessibilityNodeInfo button=findNewChat(root,0);
        if(button==null){
          result[0]=chatOutcome(false,false,
             "Accessible New chat control not visible; inspect ChatGPT UI");
          return;
        }
        boolean clicked=button.performAction(AccessibilityNodeInfo.ACTION_CLICK);
        JSONObject response=new JSONObject();
        response.put("requested",clicked).put("verified_new_chat",false)
          .put("reason",clicked?"New chat navigation clicked; inspect UI before sending":
            "Android did not accept New chat click");
        result[0]=response;
      }catch(Exception e){
        result[0]=chatOutcome(false,true,
          "Uncertain ChatGPT navigation: "+e.getClass().getSimpleName());
      }finally{done.countDown();}
    });
    try{
      if(!done.await(6,TimeUnit.SECONDS))
        return chatOutcome(false,true,"New chat navigation timed out");
    }catch(InterruptedException e){
      Thread.currentThread().interrupt();
      return chatOutcome(false,true,"New chat navigation interrupted");
    }
    return result[0];
  }
  /**
   * Safe, read-only proof that the New chat navigation actually finished.
   * A successful tap, empty old-chat composer or unchanged foreground package
   * is never sufficient to send the next autonomous-cycle checkpoint.
   */
  JSONObject verifyNewChatLanding(String previousCheckpoint) {
    final CountDownLatch done=new CountDownLatch(1);
    final JSONObject[] result={new JSONObject()};
    main.post(()->{
      try{
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(root==null||root.getPackageName()==null||
           !"com.openai.chatgpt".contentEquals(root.getPackageName())){
          result[0]=new JSONObject().put("verified",false)
            .put("reason","ChatGPT new chat not foreground");
          return;
        }
        AccessibilityNodeInfo composer=findComposer(root);
        if(composer!=null&&composer.getText()!=null&&composer.getText().length()>0){
          result[0]=new JSONObject().put("verified",false)
            .put("reason","Existing draft visible; new-chat rollover paused");
          return;
        }
        InputMethod.AccessibilityInputConnection input=chatKeyboard();
        String text=inputText(input);
        if(text!=null&&!text.isEmpty()){
          result[0]=new JSONObject().put("verified",false)
            .put("reason","Keyboard contains unsent text; preserve owner draft");
          return;
        }
        int[] evidence=new int[]{0,0}; // welcome heading, previous checkpoint marker
        inspectNewChatLanding(root,previousCheckpoint,evidence,0,new int[]{0});
        boolean clean=evidence[0]>0&&evidence[1]==0;
        result[0]=new JSONObject().put("verified",clean)
          .put("reason",clean?"New Chat welcome and empty composer verified":
            "New-chat landing not provable from visible native UI; no blind send");
      }catch(Exception e){
        try{result[0]=new JSONObject().put("verified",false)
          .put("reason","ChatGPT new-chat check failed: "+e.getClass().getSimpleName());}
        catch(Exception ignored){}
      }finally{done.countDown();}
    });
    try{if(!done.await(3,TimeUnit.SECONDS)){
      JSONObject timedOut=new JSONObject();
      try{timedOut.put("verified",false).put("reason","New-chat verification timed out");}
      catch(Exception ignored){}
      return timedOut;
    }}
    catch(InterruptedException e){Thread.currentThread().interrupt();return new JSONObject();}
    return result[0];
  }

  private void inspectNewChatLanding(AccessibilityNodeInfo node,String previousCheckpoint,
       int[] evidence,int depth,int[] count){
    if(node==null||depth>26||count[0]++>450||!node.isVisibleToUser())return;
    CharSequence text=node.getText(),desc=node.getContentDescription();
    if(!node.isEditable())for(CharSequence value:new CharSequence[]{text,desc}){
      if(value==null||value.length()>600)continue;
      String item=value.toString().trim();
      if(!previousCheckpoint.isEmpty() &&
         (item.contains("ASTERION-CYCLE-ACK:"+previousCheckpoint)||
          item.contains("ASTERION-CYCLE-DONE:"+previousCheckpoint)))evidence[1]++;
      String normalized=item.toLowerCase(java.util.Locale.ROOT)
        .replace('’','\'').replace('?', ' ').replaceAll("\\s+"," ").trim();
      boolean welcome=normalized.equals("what can i help with")||
        normalized.equals("what can i help you with")||
        normalized.equals("how can i help")||
        normalized.equals("how can i help you today")||
        normalized.equals("where should we begin")||
        normalized.equals("where should we start")||
        normalized.equals("what are you working on")||
        normalized.equals("what's on your mind today")||
        normalized.equals("ready when you are")||
        normalized.equals("comment puis-je vous aider")||
        normalized.equals("par quoi voulez-vous commencer");
      if(welcome){
        Rect b=new Rect(),screen=new Rect();
        node.getBoundsInScreen(b);
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(root!=null)root.getBoundsInScreen(screen);
        if(!b.isEmpty()&&!screen.isEmpty()&&
           b.centerY()>screen.top+screen.height()*0.1f&&
           b.centerY()<screen.top+screen.height()*0.85f)evidence[0]++;
      }
    }
    for(int i=0;i<node.getChildCount()&&count[0]<=450;i++)
      inspectNewChatLanding(node.getChild(i),previousCheckpoint,evidence,depth+1,count);
  }
  private AccessibilityNodeInfo findNewChat(AccessibilityNodeInfo node,int depth){
    if(node==null||depth>24)return null;
    CharSequence desc=node.getContentDescription(),txt=node.getText();
    String value=(desc==null?txt:desc)==null?""
      :(desc==null?txt:desc).toString().trim().toLowerCase(java.util.Locale.ROOT);
    boolean match=value.equals("new chat")||value.equals("new conversation")
      ||value.equals("start new chat")||value.equals("start a new chat")
      ||value.equals("nouvelle conversation")||value.equals("nouvelle discussion");
    if(match&&node.isVisibleToUser()){
      AccessibilityNodeInfo parent=node;
      for(int i=0;i<4&&parent!=null;i++){
        if(parent.isEnabled()&&parent.isClickable()&&parent.isVisibleToUser())
          return parent;
        parent=parent.getParent();
      }
    }
    for(int i=0;i<node.getChildCount();i++){
      AccessibilityNodeInfo found=findNewChat(node.getChild(i),depth+1);
      if(found!=null)return found;
    }
    return null;
  }
  private JSONObject chatOutcome(boolean sent,boolean uncertain,String reason){
    JSONObject result=new JSONObject();
    try {
      result.put("sent",sent).put("uncertain",uncertain).put("reason",reason);
    }catch(Exception ignored){}
    return result;
  }
  /**
   * Observe an explicit, unique terminal receipt in the assistant's visible
   * ChatGPT reply. A Send tap and a still-generating reply are NOT completion.
   *
   * The receipt token never occurs verbatim in the outgoing prompt (the model
   * constructs it from its checkpoint ID), so observing it is independent
   * evidence that an actual assistant reply reached the UI.
   */
  JSONObject observeCycleResponse(String checkpoint) {
    final JSONObject[] result={new JSONObject()};
    final CountDownLatch finished=new CountDownLatch(1);
    main.post(()->{
      try {
        JSONObject evidence=new JSONObject().put("visible",false)
          .put("generating",false).put("finished",false);
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(root==null||root.getPackageName()==null||
           !"com.openai.chatgpt".contentEquals(root.getPackageName())) {
          result[0]=evidence;return;
        }
        String accepted="ASTERION-CYCLE-ACK:"+checkpoint;
        String complete="ASTERION-CYCLE-DONE:"+checkpoint;
        boolean[] flags=new boolean[3]; // ack, done, generating
        String[] spokenQuestion={""};
        observeMarkers(root,accepted,complete,flags,spokenQuestion,0,new int[]{0});
        evidence.put("visible",flags[0]||flags[1]||!spokenQuestion[0].isEmpty())
          .put("generating",flags[2]).put("finished",flags[1])
          .put("voice_question",spokenQuestion[0]);
        result[0]=evidence;
      }catch(Exception ignored){}finally{finished.countDown();}
    });
    try{if(!finished.await(3,TimeUnit.SECONDS))return new JSONObject();}
    catch(InterruptedException e){Thread.currentThread().interrupt();return new JSONObject();}
    return result[0];
  }
  private void observeMarkers(AccessibilityNodeInfo node,String accepted,String complete,
       boolean[] flags,String[] spokenQuestion,int depth,int[] seen) {
    if(node==null||depth>28||seen[0]++>=450||!node.isVisibleToUser())return;
    CharSequence value=node.getText(),description=node.getContentDescription();
    if(!node.isEditable()) {
      for(CharSequence item:new CharSequence[]{value,description}) {
        if(item==null)continue;
        String text=item.toString();
        if(text.length()>25000)continue;
        if(text.contains(accepted))flags[0]=true;
        if(text.contains(complete))flags[1]=true;
        // A question is only accepted from a visible non-editable reply
        // containing this exact cycle's checkpoint token.
        String prefix="ASTERION-VOICE-ASK:"+complete.substring(
            "ASTERION-CYCLE-DONE:".length())+"|";
        int begin=text.indexOf(prefix);
        if(begin>=0){
          String candidate=text.substring(begin+prefix.length());
          int end=candidate.indexOf('\n');
          if(end>=0)candidate=candidate.substring(0,end);
          candidate=candidate.trim();
          if(candidate.length()>=2&&candidate.length()<=700)
            spokenQuestion[0]=candidate;
        }
        String label=text.trim().toLowerCase(java.util.Locale.ROOT);
        if(label.equals("stop generating")||label.equals("stop responding")||
           label.equals("stop response")||label.equals("arrêter la génération")||
           label.equals("arrêter la réponse"))flags[2]=true;
      }
    }
    for(int i=0;i<node.getChildCount()&&seen[0]<450;i++)
      observeMarkers(node.getChild(i),accepted,complete,flags,spokenQuestion,depth+1,seen);
  }

  /** Focus the real visible ChatGPT composer before attempting native keyboard input.
   * Returns requested/ready separately; foreground and keyboard state must be
   * checked again before sending. Never overwrite another user's draft.
   */
  JSONObject prepareChatKeyboard(){
    final CountDownLatch done=new CountDownLatch(1);
    final JSONObject[] result={new JSONObject()};
    main.post(()->{
      try{
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(root==null||root.getPackageName()==null||
           !"com.openai.chatgpt".contentEquals(root.getPackageName())){
          result[0]=new JSONObject().put("ready",false).put("reason","ChatGPT is not foreground");
        }else if(chatKeyboard()!=null){
          result[0]=new JSONObject().put("ready",true).put("reason","Android keyboard focused");
        }else{
          AccessibilityNodeInfo field=findComposer(root);
          boolean pressed=field!=null&&field.performAction(AccessibilityNodeInfo.ACTION_CLICK);
          if(!pressed){
            DisplayMetrics metrics=new DisplayMetrics();
            android.view.WindowManager wm=(android.view.WindowManager)getSystemService(WINDOW_SERVICE);
            wm.getDefaultDisplay().getRealMetrics(metrics);
            // Tap the INPUT REGION, never the trailing Send / Stop control.
            float x=metrics.widthPixels*0.39f;
            float y=metrics.heightPixels*0.925f;
            Path point=new Path();point.moveTo(x,y);
            GestureDescription gesture=new GestureDescription.Builder()
              .addStroke(new GestureDescription.StrokeDescription(point,0,70)).build();
            pressed=dispatchGesture(gesture,new GestureResultCallback(){},main);
          }
          result[0]=new JSONObject().put("ready",false)
            .put("focus_requested",pressed)
            .put("reason",pressed?"Waiting for visible ChatGPT keyboard":"Composer focus unavailable");
        }
      }catch(Exception e){
        try{result[0]=new JSONObject().put("ready",false)
          .put("reason","Keyboard preparation failed: "+e.getClass().getSimpleName());}
        catch(Exception ignored){}
      }finally{done.countDown();}
    });
    try{done.await(3,TimeUnit.SECONDS);}catch(InterruptedException e){Thread.currentThread().interrupt();}
    return result[0];
  }
  /**
   * Resume the EXISTING ChatGPT Android task, never launch a generic ChatGPT
   * home intent while a cycle is active. The latter can navigate to a blank
   * new conversation even though no 20-message rollover was authorized.
   * Samsung Recents includes an exact accessible ChatGPT task card. Fail
   * closed if the original task or its card cannot be identified.
   */
  JSONObject requestChatForeground(){
    final PartnerRemoteAuthority.Scope original;
    try{original=PartnerRemoteAuthority.capture(this);}
    catch(SecurityException changed){return restorationResult(false,false,false,"not_dispatched","Original foreground authorization changed");}
    java.util.function.BooleanSupplier current=()->{
      try{
        PartnerRemoteAuthority.check(original);
        if(original!=null&&!ControlSecurityPolicy.canTool(this,"control_phone_chat_direct")){
          original.retire();return false;
        }
        return active==this;
      }catch(SecurityException changed){return false;}
    };
    return requestChatForeground(current,current);
  }
  JSONObject requestChatForeground(java.util.function.BooleanSupplier initial,java.util.function.BooleanSupplier current){
    final AppLaunchAdmission admission=new AppLaunchAdmission();
    final CountDownLatch done=new CountDownLatch(1);
    final JSONObject[] output={null};
    boolean posted=main.post(()->{
      boolean deferred=false;
      try{
        if(!admission.current(()->active==this&&initial.getAsBoolean())){
          output[0]=restorationResult(false,false,false,"not_dispatched","Original foreground request withdrawn");return;
        }
        AccessibilityNodeInfo root=getRootInActiveWindow();
        String pkg=root==null||root.getPackageName()==null?
          "":root.getPackageName().toString();
        if("com.openai.chatgpt".equals(pkg)){
          if(admission.current(()->active==this&&initial.getAsBoolean()))
            output[0]=restorationResult(false,true,false,"already_foreground","Existing ChatGPT task is foreground");
          return;
        }
        if(verifiedRecents(root)){
          activateExistingChatTask(output,admission,()->active==this&&initial.getAsBoolean());
          return;
        }
        if(!admission.claim(()->active==this&&initial.getAsBoolean())){
          output[0]=restorationResult(false,false,false,"not_dispatched","Original foreground request withdrawn");return;
        }
        if(!performGlobalAction(GLOBAL_ACTION_RECENTS)){
          output[0]=restorationResult(false,false,true,"restore_not_verified","Could not open recent tasks; original ChatGPT conversation preserved");return;
        }
        // The admitted Recents navigation is not a task selection. Its
        // delayed click needs the same live authority, and can be withdrawn.
        deferred=main.postDelayed(()->{
          try{activateExistingChatTask(output,admission,()->active==this&&current.getAsBoolean());}
          finally{admission.finish();done.countDown();}
        },420L);
        if(!deferred)output[0]=restorationResult(false,false,true,"outcome_unknown","Recent-task restoration outcome uncertain");
      }catch(Exception e){
        output[0]=restorationResult(false,false,admission.attempted(),admission.attempted()?"outcome_unknown":"not_dispatched",
          admission.attempted()?"Original ChatGPT task restoration outcome uncertain":"Original ChatGPT task unavailable");
      }finally{
        if(!deferred){admission.finish();done.countDown();}
      }
    });
    if(!posted){admission.withdraw();return restorationResult(false,false,false,"not_dispatched","Original task restoration was not queued");}
    boolean finished;
    try{finished=done.await(3,TimeUnit.SECONDS);}
    catch(InterruptedException stopped){Thread.currentThread().interrupt();finished=false;}
    if(!finished){
      boolean attempted=admission.withdraw();
      return restorationResult(false,false,attempted,attempted?"outcome_unknown":"not_dispatched",
        attempted?"Original ChatGPT task restoration outcome uncertain; inspect foreground":"Original ChatGPT task restoration timed out before dispatch; queued request withdrawn");
    }
    return output[0]!=null?output[0]:restorationResult(false,false,admission.attempted(),
      admission.attempted()?"outcome_unknown":"not_dispatched","Original task restoration unavailable");
  }
  private static JSONObject restorationResult(boolean requested,boolean foreground,boolean attempted,String state,String reason){
    JSONObject result=new JSONObject();
    try{
      result.put("requested","outcome_unknown".equals(state)?JSONObject.NULL:requested)
        .put("already_foreground",foreground).put("verified_foreground",foreground)
        .put("existing_task_preserved",requested||foreground).put("dispatch_attempted",attempted)
        .put("status",state).put("retry_safe",false).put("reason",reason);
    }catch(Exception ignored){}
    return result;
  }
  private void activateExistingChatTask(JSONObject[] output,AppLaunchAdmission admission,
      java.util.function.BooleanSupplier current){
    try{
      if(!admission.current(current)){
        output[0]=restorationResult(false,false,admission.attempted(),admission.attempted()?"outcome_unknown":"not_dispatched","Original task selection withdrawn");return;
      }
      AccessibilityNodeInfo root=getRootInActiveWindow();
      if(!verifiedRecents(root)){
        output[0]=restorationResult(false,false,admission.attempted(),"restore_not_verified",
          "Recent tasks view could not be verified; no new-chat intent used");return;
      }
      AccessibilityNodeInfo card=findChatRecentCard(root);
      if(card==null){
        output[0]=restorationResult(false,false,admission.attempted(),"restore_not_verified",
          "Existing ChatGPT task card not visible or unique; refusing new conversation");return;
      }
      if(!admission.claim(current)){
        output[0]=restorationResult(false,false,admission.attempted(),admission.attempted()?"outcome_unknown":"not_dispatched","Original task selection withdrawn");return;
      }
      boolean clicked=card.performAction(AccessibilityNodeInfo.ACTION_CLICK);
      output[0]=restorationResult(clicked,false,true,clicked?"requested":"restore_not_verified",
        clicked?"Existing ChatGPT task selected; verifying foreground":"Could not select existing ChatGPT task; no launch-intent fallback");
    }catch(Exception e){
      output[0]=restorationResult(false,false,admission.attempted(),admission.attempted()?"outcome_unknown":"not_dispatched",
        "Recent-task restoration unavailable");
    }
  }
  private boolean verifiedRecents(AccessibilityNodeInfo root){
    if(root==null||root.getPackageName()==null)return false;
    String pkg=root.getPackageName().toString();
    // A normal app can imitate the text 'Close all'. Require Android's
    // SystemUI or the owner's Samsung launcher as the actual active root.
    if(!"com.android.systemui".equals(pkg)&&!"com.sec.android.app.launcher".equals(pkg))return false;
    return isSamsungRecents(root,0);
  }
  private boolean isSamsungRecents(AccessibilityNodeInfo node,int depth){
    if(node==null||depth>25)return false;
    for(CharSequence t:new CharSequence[]{node.getText(),node.getContentDescription()}){
      if(t==null)continue;
      String s=t.toString().trim().toLowerCase(java.util.Locale.ROOT);
      if(s.equals("close all")||s.equals("tout fermer")||
         s.equals("fermer tout"))return true;
    }
    for(int i=0;i<node.getChildCount();i++)
      if(isSamsungRecents(node.getChild(i),depth+1))return true;
    return false;
  }
  private AccessibilityNodeInfo findChatRecentCard(AccessibilityNodeInfo root){
    java.util.HashSet<AccessibilityNodeInfo> matches=new java.util.HashSet<>();
    if(!collectChatRecentCards(root,0,new int[]{0},matches)||matches.size()!=1)return null;
    return matches.iterator().next();
  }
  private boolean collectChatRecentCards(AccessibilityNodeInfo node,int depth,int[] checked,
      java.util.Set<AccessibilityNodeInfo> matches){
    if(node==null)return true;
    if(depth>25||checked[0]++>=400)return false; // incomplete tree is not a proof of uniqueness
    if(node.isVisibleToUser()){
      for(CharSequence value:new CharSequence[]{node.getText(),node.getContentDescription()}){
        if(value==null||!"chatgpt".equalsIgnoreCase(value.toString().trim()))continue;
        AccessibilityNodeInfo cursor=node;
        for(int i=0;i<4&&cursor!=null;i++){
          if(cursor.isVisibleToUser()&&cursor.isEnabled()&&cursor.isClickable()){
            matches.add(cursor);break;
          }
          cursor=cursor.getParent();
        }
      }
    }
    if(matches.size()>1)return false;
    for(int i=0;i<node.getChildCount();i++)
      if(!collectChatRecentCards(node.getChild(i),depth+1,checked,matches))return false;
    return true;
  }
  JSONObject sendChatMessage(String message) {
    if(message==null||message.isEmpty()||message.length()>12000)
      return chatOutcome(false,false,"Message exceeds the bounded verified editor capacity");
    final CountDownLatch done=new CountDownLatch(1);
    final JSONObject[] output={chatOutcome(false,true,"Native keyboard dispatch did not finish")};
    main.post(()->{
      try {
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(root==null||root.getPackageName()==null||
           !"com.openai.chatgpt".contentEquals(root.getPackageName())){
          output[0]=chatOutcome(false,false,"ChatGPT Android app is not foreground");
          done.countDown();return;
        }
        // No ACTION_SET_TEXT injection: send through Android's active keyboard.
        keyboardChatSend(message,output,done);
      }catch(Exception e){
        output[0]=chatOutcome(false,false,
          "ChatGPT keyboard dispatch failed: "+e.getClass().getSimpleName());
        done.countDown();
      }
    });
    boolean finished=false;
    try{finished=done.await(11,TimeUnit.SECONDS);}
    catch(InterruptedException e){Thread.currentThread().interrupt();}
    if(!finished)return chatOutcome(false,true,
      "Keyboard dispatch timed out; inspect before retry");
    return output[0];
  }
  @Override public void onInterrupt() { }
  @Override public void onDestroy() { if(active == this) active = null; super.onDestroy(); }
  public boolean action(JSONObject a) {return action(a,null);}

  /** Local owner selection, held in memory only. There is deliberately no
   * wire format that can supply this authority through /input. */
  final class ForwardSearch {
    private final ControlScreenSearch.Scope scope;
    private final ControlScreenTranslation.Pin pin;
    private final JSONObject identity;
    private final String pairingToken;
    private ForwardSearch(ControlScreenSearch.Scope scope,ControlScreenTranslation.Pin pin)throws Exception{
      this.scope=scope;this.pin=pin;
      pairingToken=getSharedPreferences("agent",MODE_PRIVATE).getString("token","");
      identity=foregroundTargetIdentity(scope.pkg());
      if(identity==null||!pin.current()||pin.access()!=ControlAccessibilityService.this||
          pin.generation()!=scope.generation()||!inputAllowed())throw new SecurityException();
    }
    private boolean inputAllowed(){
      android.content.SharedPreferences prefs=getSharedPreferences("agent",MODE_PRIVATE);
      return active==ControlAccessibilityService.this&&AgentService.running&&
          prefs.getBoolean(AgentService.PREF_REMOTE_ENABLED,false)&&pairingToken.length()>32&&
          pairingToken.equals(prefs.getString("token",""))&&ControlSecurityPolicy.canRemote(ControlAccessibilityService.this,"POST","/input");
    }
    boolean advance(ControlScreenSearch.Sample before,java.util.function.BooleanSupplier stop){
      if(!inputAllowed()||stop.getAsBoolean())return false;
      return action(new JSONObject(),()->{
        if(stop.getAsBoolean()||!inputAllowed()||!pin.current())return false;
        CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
        if(frame==null||frame.generation!=scope.generation()||frame.capturedElapsedMs<before.elapsed()||
            android.os.SystemClock.elapsedRealtime()-before.elapsed()>ControlScreenContext.FRESH_MS)return false;
        JSONObject fresh=visibleScreen(frame);
        if(fresh==null||fresh.getBoolean("truncated")||fresh.getInt("window_id")!=scope.window()||
            !scope.pkg().equals(fresh.opt("foreground_package"))||!before.rows().equals(fresh.getJSONArray("regions").toString()))return false;
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(!targetWindow(root,scope.pkg(),scope.window()))return false;
        java.util.ArrayList<AccessibilityNodeInfo> options=new java.util.ArrayList<>();
        if(!collectScrollable(root,scope,0,new int[]{250},options)||options.size()!=1)return false;
        AccessibilityNodeInfo target=options.get(0);
        JSONObject installed=foregroundTargetIdentity(scope.pkg());
        if(installed==null||!TargetedInputPolicy.identity(scope.pkg(),identity.getString("signer"),
            identity.getLong("version_code"),identity.getLong("update_ms"),installed.getString("package"),
            installed.getString("signer"),installed.getLong("version_code"),installed.getLong("update_ms")))return false;
        if(!target.refresh()||!samePublicNode(target,scope)||!scrollable(target)||
            !targetWindow(getRootInActiveWindow(),scope.pkg(),scope.window())||!pin.current()||
            !inputAllowed()||stop.getAsBoolean())return false;
        return target.performAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_DOWN.getId());
      });
    }
  }
  ForwardSearch forwardSearch(ControlScreenSearch.Scope scope,ControlScreenTranslation.Pin pin)throws Exception{
    return new ForwardSearch(scope,pin);
  }
  private static boolean samePublicNode(AccessibilityNodeInfo n,ControlScreenSearch.Scope scope){
    return n!=null&&n.getWindowId()==scope.window()&&n.getPackageName()!=null&&scope.pkg().contentEquals(n.getPackageName())&&
        n.isVisibleToUser()&&!n.isEditable()&&!n.isPassword()&&n.getInputType()==0&&
        (Build.VERSION.SDK_INT<34||!n.isAccessibilityDataSensitive());
  }
  private static boolean scrollable(AccessibilityNodeInfo n){
    return n.isEnabled()&&n.isScrollable()&&n.getRangeInfo()==null&&
        n.getActionList().contains(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_DOWN);
  }
  private static boolean collectScrollable(AccessibilityNodeInfo n,ControlScreenSearch.Scope scope,int depth,
                                           int[] left,List<AccessibilityNodeInfo> found){
    if(depth>12||--left[0]<0||n==null)return false;
    if(!samePublicNode(n,scope))return true;
    if(scrollable(n))found.add(n);
    if(found.size()>1)return false;
    for(int i=0;i<n.getChildCount();i++)
      if(!collectScrollable(n.getChild(i),scope,depth+1,left,found))return false;
    return true;
  }
  private interface LocalInput {boolean perform()throws Exception;}
  private boolean action(JSONObject a,LocalInput local) {
    final String cmd = a.optString("action", "");
    if(Looper.myLooper()==Looper.getMainLooper())
      throw new IllegalStateException("Remote input must run off the accessibility main thread");
    final RemoteInputTicket ticket=new RemoteInputTicket();
    final android.content.SharedPreferences pairing=getSharedPreferences("agent",MODE_PRIVATE);
    final String authorizedToken=pairing.getString("token","");
    Runnable dispatch=()->{
      if(!ticket.begin())return;
      if(active!=this||!AgentService.running||!pairing.getBoolean(AgentService.PREF_REMOTE_ENABLED,false)||
         authorizedToken.length()<=32||!authorizedToken.equals(pairing.getString("token",""))||
         !ControlSecurityPolicy.canRemote(this,"POST","/input")){
        ticket.complete(false);return;
      }
      try {
      if(local!=null){
        try{ticket.complete(local.perform());}catch(Exception uncertain){ticket.uncertain();}
        return;
      }
      switch(cmd) {
        case "back": ticket.complete(performGlobalAction(GLOBAL_ACTION_BACK)); return;
        case "home": ticket.complete(performGlobalAction(GLOBAL_ACTION_HOME)); return;
        case "recents": ticket.complete(performGlobalAction(GLOBAL_ACTION_RECENTS)); return;
        case "notifications": ticket.complete(performGlobalAction(GLOBAL_ACTION_NOTIFICATIONS)); return;
        case "type": {
          boolean result=false;
          AccessibilityNodeInfo root = getRootInActiveWindow();
          AccessibilityNodeInfo target = root == null ? null : root.findFocus(AccessibilityNodeInfo.FOCUS_INPUT);
          InputMethod.AccessibilityInputConnection nativeKeyboard=chatKeyboard();
          if(nativeKeyboard!=null){
            String current=inputText(nativeKeyboard);
            String intended=a.optString("text");
            if(current!=null&&current.isEmpty()&&!intended.isEmpty()&&intended.length()<=3800){
              nativeKeyboard.commitText(intended,1,null);
              result=intended.equals(inputText(nativeKeyboard));
            }
          }else if (target != null && target.isEditable() && !"com.openai.chatgpt".equals(
              root==null||root.getPackageName()==null?"":root.getPackageName().toString())) {
            Bundle b = new Bundle();
            b.putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE,a.optString("text"));
            result=target.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT,b);
          }
          ticket.complete(result); return;
        }
        case "tap": case "swipe": case "long_press": {
          DisplayMetrics metrics=new DisplayMetrics();
          android.view.WindowManager manager=getSystemService(android.view.WindowManager.class);
          if(manager==null){ticket.complete(false);return;}
          manager.getDefaultDisplay().getRealMetrics(metrics);
          int sourceW=metrics.widthPixels,sourceH=metrics.heightPixels;
          if(a.has("preview_width")||a.has("preview_height")){
            int requestedW=exactDimension(a,"preview_width"),requestedH=exactDimension(a,"preview_height");
            CaptureService.Frame frame=CaptureService.currentFrame(5000L);
            if(frame==null||!ScreenGesturePolicy.compatible(requestedW,requestedH,frame.width,frame.height,
                frame.nativeWidth,frame.nativeHeight,metrics.widthPixels,metrics.heightPixels)){
              ticket.complete(false);return;
            }
            sourceW=requestedW;sourceH=requestedH;
          }
          float x=validatedCoordinate(a,"x",sourceW,metrics.widthPixels),
                y=validatedCoordinate(a,"y",sourceH,metrics.heightPixels);
          Path p = new Path(); p.moveTo(x,y);
          long duration = 55;
          if(cmd.equals("swipe")){
            p.lineTo(validatedCoordinate(a,"x2",sourceW,metrics.widthPixels),
                     validatedCoordinate(a,"y2",sourceH,metrics.heightPixels));
            duration=Math.max(100,Math.min(5000,a.optLong("duration_ms",400)));
          }
          if(cmd.equals("long_press")) duration = Math.max(550,Math.min(2500,a.optLong("duration_ms",900)));
          GestureDescription gd = new GestureDescription.Builder().addStroke(new GestureDescription.StrokeDescription(p,0,duration)).build();
          boolean dispatched=dispatchGesture(gd,new GestureResultCallback() {
            @Override public void onCompleted(GestureDescription g){ticket.complete(true);}
            @Override public void onCancelled(GestureDescription g){ticket.complete(false);}
          },main);
          // dispatchGesture can return false without delivering a callback.
          // Return a real rejection immediately instead of blocking for 7s.
          if(!dispatched)ticket.complete(false);
          return;
        }
        case "click_view": case "observe_view":
          ticket.complete(exactViewAction(a,"click_view".equals(cmd)));return;
        case "click_text": {
          boolean result=false;
          AccessibilityNodeInfo root=getRootInActiveWindow(); String text=a.optString("text");
          if(root != null && !text.isEmpty()) {
            for(AccessibilityNodeInfo n : root.findAccessibilityNodeInfosByText(text)) {
              AccessibilityNodeInfo clickable=n;
              while(clickable!=null && !clickable.isClickable()) clickable=clickable.getParent();
              if(clickable!=null && clickable.performAction(AccessibilityNodeInfo.ACTION_CLICK)) {result=true;break;}
            }
          }
          ticket.complete(result);return;
        }
        default: ticket.complete(false);
      }
    }catch(Exception e){ticket.complete(false);}
    };
    if(!main.post(dispatch))ticket.rejectBeforeDispatch();
    try{return ticket.await(7,TimeUnit.SECONDS);}
    finally{main.removeCallbacks(dispatch);}
  }
  /** Exact semantic view action, without global gestures, parent walk,
   * coordinate fallback or system permission UI. */
  private JSONObject foregroundTargetIdentity(String pkg)throws Exception{
    if(pkg.isEmpty()||pkg.equals(getPackageName()))return null;
    android.content.pm.PackageManager pm=getPackageManager();
    android.content.pm.PackageInfo installed=pm.getPackageInfo(pkg,0);
    if(installed.applicationInfo==null||(installed.applicationInfo.flags&
      (android.content.pm.ApplicationInfo.FLAG_SYSTEM|android.content.pm.ApplicationInfo.FLAG_UPDATED_SYSTEM_APP))!=0)
      return null;
    return new JSONObject().put("package",pkg).put("signer",AppBridge.signer(this,pkg))
      .put("version_code",installed.getLongVersionCode()).put("update_ms",installed.lastUpdateTime);
  }
  private boolean targetIdentityMatches(JSONObject expected)throws Exception{
    JSONObject installed=foregroundTargetIdentity(expected.getString("expected_package"));
    return installed!=null&&TargetedInputPolicy.identity(
      expected.getString("expected_package"),expected.getString("expected_signer"),
      expected.getLong("expected_version_code"),expected.getLong("expected_update_ms"),
      installed.getString("package"),installed.getString("signer"),installed.getLong("version_code"),installed.getLong("update_ms"));
  }
  private static boolean targetWindow(AccessibilityNodeInfo root,String pkg,int windowId){
    if(root==null||root.getWindowId()!=windowId||!pkg.contentEquals(root.getPackageName()==null?"":root.getPackageName()))return false;
    AccessibilityWindowInfo window=root.getWindow();
    return window!=null&&window.getType()==AccessibilityWindowInfo.TYPE_APPLICATION&&window.isActive()&&window.isFocused();
  }
  private static boolean exactNode(AccessibilityNodeInfo node,String pkg,int windowId,String id,String text,boolean click){
    return node!=null&&TargetedInputPolicy.node(pkg,windowId,id,text,
      node.getPackageName()==null?"":node.getPackageName().toString(),node.getWindowId(),
      node.getViewIdResourceName(),node.getText()==null?"":node.getText().toString(),
      node.getContentDescription()==null?"":node.getContentDescription().toString(),
      node.isVisibleToUser(),node.isEnabled(),node.isClickable(),click);
  }
  private boolean exactViewAction(JSONObject a,boolean click)throws Exception{
    if(a.length()!=7)return false;
    for(String key:new String[]{"action","expected_package","expected_signer","view_id","text"})
      if(!(a.opt(key) instanceof String))return false;
    for(String key:new String[]{"expected_version_code","expected_update_ms"})
      if(!(a.opt(key) instanceof Integer)&&!(a.opt(key) instanceof Long))return false;
    String pkg=a.getString("expected_package"),id=a.getString("view_id"),text=a.getString("text");
    if(!TargetedInputPolicy.valid(pkg,a.getString("expected_signer"),a.getLong("expected_version_code"),
      a.getLong("expected_update_ms"),id,text)||!targetIdentityMatches(a))return false;
    AccessibilityNodeInfo root=getRootInActiveWindow();if(root==null)return false;
    int windowId=root.getWindowId();if(!targetWindow(root,pkg,windowId))return false;
    List<AccessibilityNodeInfo> found=root.findAccessibilityNodeInfosByViewId(id);
    if(found==null||found.size()>128)return false;
    AccessibilityNodeInfo target=null;
    for(AccessibilityNodeInfo node:found){
      if(node==null||!pkg.contentEquals(node.getPackageName()==null?"":node.getPackageName())||
         node.getWindowId()!=windowId||!id.equals(node.getViewIdResourceName()))continue;
      if(!text.contentEquals(node.getText()==null?"":node.getText())&&
         !text.contentEquals(node.getContentDescription()==null?"":node.getContentDescription()))continue;
      if(target!=null)return false;
      target=node;
    }
    if(target==null||!targetIdentityMatches(a)||!targetWindow(getRootInActiveWindow(),pkg,windowId)||
       !target.refresh()||!exactNode(target,pkg,windowId,id,text,click))return false;
    if(!targetWindow(getRootInActiveWindow(),pkg,windowId)||!ControlSecurityPolicy.canRemote(this,"POST","/input"))return false;
    return !click||target.performAction(AccessibilityNodeInfo.ACTION_CLICK);
  }
  private static int exactDimension(JSONObject value,String name)throws Exception{
    Object raw=value.get(name);
    if(!(raw instanceof Integer)&&!(raw instanceof Long))
      throw new IllegalArgumentException("Preview geometry must use integer pixels");
    long n=((Number)raw).longValue();
    if(n<1||n>8192)throw new IllegalArgumentException("Invalid preview geometry");
    return (int)n;
  }
  private static float validatedCoordinate(JSONObject value,String name,int source,int destination)throws Exception{
    Object raw=value.get(name);
    if(!(raw instanceof Number))throw new IllegalArgumentException("Invalid remote gesture coordinate");
    return ScreenGesturePolicy.coordinate(((Number)raw).doubleValue(),source,destination);
  }
  /** Current visible package, sampled on Accessibility's main thread.
   * Used only to prevent screen evidence from crossing application boundaries.
   */
  String currentPackage(){
    final String[] name={""};
    final CountDownLatch completed=new CountDownLatch(1);
    main.post(()->{
      try{
        AccessibilityNodeInfo root=getRootInActiveWindow();
        if(root!=null&&root.getPackageName()!=null)name[0]=root.getPackageName().toString();
      }catch(Exception ignored){}finally{completed.countDown();}
    });
    try{completed.await(2,TimeUnit.SECONDS);}
    catch(InterruptedException e){Thread.currentThread().interrupt();}
    return name[0];
  }
  /** A local one-shot observation is not the remote control tree export.
   * Keep the main-thread read cancellable and scoped to the live projection. */
  JSONObject visibleScreen(CaptureService.Frame frame){
    return ControlScreenContext.visibleScreen(this,main,frame);
  }
  public JSONObject dump() {
    final CountDownLatch done = new CountDownLatch(1);
    final JSONObject result = new JSONObject();
    main.post(() -> { try {
      AccessibilityNodeInfo root=getRootInActiveWindow();
      result.put("available",root!=null);
      result.put("foreground_package",root==null||root.getPackageName()==null?"":root.getPackageName().toString());
      result.put("exact_view_binding_v1",true);
      if(root!=null){
        String pkg=result.optString("foreground_package");
        try{
          JSONObject identity=foregroundTargetIdentity(pkg);
          if(identity!=null&&targetWindow(getRootInActiveWindow(),pkg,root.getWindowId()))
            result.put("foreground_identity",identity);
        }catch(Exception unavailable){/* No verified identity, no target binding. */}
      }
      InputMethod ime=Build.VERSION.SDK_INT>=33?getInputMethod():null;
      EditorInfo editor=ime==null?null:ime.getCurrentInputEditorInfo();
      result.put("keyboard",new JSONObject().put("active",ime!=null&&ime.getCurrentInputStarted())
        .put("editor_package",editor==null?"":editor.packageName)
        .put("ime_action",editor==null?-1:editor.imeOptions&EditorInfo.IME_MASK_ACTION)
        .put("draft_empty",editor!=null&&"com.openai.chatgpt".equals(editor.packageName)
          &&"".equals(inputText(chatKeyboard()))));
      if(root!=null)result.put("root",node(root,0,new int[]{0}));
    }catch(Exception ignore){} finally {done.countDown();} });
    try{done.await(4,TimeUnit.SECONDS);}catch(InterruptedException e){Thread.currentThread().interrupt();}
    return result;
  }
  private JSONObject node(AccessibilityNodeInfo n,int depth,int[] count) throws Exception {
    JSONObject o=new JSONObject(); count[0]++;
    o.put("class",String.valueOf(n.getClassName()));o.put("password",n.isPassword());o.put("text",n.isPassword()?"":String.valueOf(n.getText()==null?"":n.getText()));
    o.put("description",n.isPassword()?"":String.valueOf(n.getContentDescription()==null?"":n.getContentDescription()));
    o.put("id",n.getViewIdResourceName());o.put("clickable",n.isClickable());
    Rect b=new Rect();n.getBoundsInScreen(b);o.put("bounds",new JSONArray().put(b.left).put(b.top).put(b.right).put(b.bottom));
    if(depth<12&&count[0]<250){JSONArray children=new JSONArray();for(int i=0;i<n.getChildCount()&&count[0]<250;i++){AccessibilityNodeInfo child=n.getChild(i);if(child!=null)children.put(node(child,depth+1,count));}o.put("children",children);}
    return o;
  }
}
