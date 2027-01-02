package com.asterion.control;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.os.CancellationSignal;
import android.widget.EditText;
import android.widget.LinearLayout;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.ByteArrayOutputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.security.MessageDigest;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.function.IntSupplier;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Optional Nexus entry within the existing source menu, not an always-on
 * technical surface. Nexus remains the consent and publication authority. */
final class NexusOperationalPanel implements AutoCloseable {
    private final Activity owner;private final Executor work;private final IntSupplier allocate;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    private int pending=-1;private String mode,project,specialistMode;private JSONObject specialistBrief;private NexusOperationalLibraryClient.Consent consent;private NexusOperationalLibraryClient.ReadLease read;
    private CancellationSignal stop;private NexusNativeKnowledgeSession knowledge;private final java.util.LinkedHashMap<String,NexusNativeKnowledgeSession.Selection> knowledgeSelection=new java.util.LinkedHashMap<>();private NexusSpecialistDelivery specialistPair;private File staged;private NexusOperationalLibraryProtocol.WriteRequest writeRequest;private boolean busy;
    NexusOperationalPanel(Activity owner,Executor work,IntSupplier allocate,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.owner=owner;this.work=work;this.allocate=allocate;this.active=active;this.notice=notice;this.runtime=runtime;}
    boolean pending(){return pending>=0||busy||knowledge!=null;}
    void startRead(){if(pending())return;new AlertDialog.Builder(owner).setTitle("Choose Nexus source")
        .setItems(new String[]{"Library original","Character Knowledge","Exact native Knowledge or Executable revision","Signed creative asset delivery","Signed Animation plan","Signed Animation result"},(d,which)->{if(which<3)startScopedRead(which);else selectSpecialist(which==3?NexusOperationalLibraryProtocol.REQUEST_ASSET:which==4?NexusOperationalLibraryProtocol.REQUEST_ANIMATION:NexusOperationalLibraryProtocol.REQUEST_ANIMATION_RESULT);}).setNegativeButton("Cancel",null).show();}
    private void selectSpecialist(String requestedMode){if(pending())return;specialistMode=requestedMode;mode="select-specialist";pending=allocate.getAsInt();
        try{owner.startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION),pending);}
        catch(RuntimeException missing){pending=-1;retire();notice.accept("No signed brief picker is available.");}}
    private void prepareSpecialist(Uri uri){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;String selected=specialistMode;
        work.execute(()->{try{
            byte[] raw;try(InputStream input=owner.getContentResolver().openInputStream(uri)){if(input==null)throw new java.io.IOException("Missing exact signed brief");raw=input.readNBytes(96*1024+1);}
            if(raw.length==0||raw.length>96*1024)throw new SecurityException("Unsupported signed brief extent");
            String wire=java.nio.charset.StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(raw)).toString();
            JSONObject brief=new JSONObject(wire);NexusLibraryProtocol.require(wire.equals(NexusSpecialistDelivery.canonical(brief)),"Canonical signed brief required");
            boolean asset=NexusOperationalLibraryProtocol.REQUEST_ASSET.equals(selected);NexusSpecialistDelivery.verifiedSigner(brief,"asterion.control.library.v1."+(asset?"asset":"animation")+".brief\n");
            cancel.throwIfCanceled();JSONObject body=brief.getJSONObject("body");
            owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()){retire();return;}specialistBrief=brief;
                new AlertDialog.Builder(owner).setTitle("Review exact signed brief").setMessage(body.optString("project")+" · "+body.optString("name")+"\nNexus checks the signed project and asks for its own owner consent. No generic access is granted.")
                    .setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setPositiveButton("Open in Nexus",(d,w)->{try{
                        consent=NexusOperationalLibraryClient.specialistConsent(owner,selected,wire);mode="specialist";pending=allocate.getAsInt();owner.startActivityForResult(consent.intent(),pending);
                    }catch(Exception unavailable){pending=-1;retire();notice.accept("Nexus specialist consent unavailable.");}}).show();});
        }catch(Exception failed){failed("The selected signed project brief is invalid or unavailable.");}});
    }
    private void receiveSpecialist(Intent result){try{
        if(NexusOperationalLibraryProtocol.REQUEST_ANIMATION.equals(specialistMode)){
            JSONObject receipt=consent.acceptPlan(result);notice.accept("Private Animation plan retained in Nexus · "+receipt.optString("brief").substring(0,12)+". No finished result claimed.");retire();return;
        }
        read=consent.acceptRead(result);consent=null;busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;var lease=read;JSONObject brief=specialistBrief;
        work.execute(()->{NexusSpecialistDelivery pair=null;try{
            pair=NexusSpecialistDelivery.read(lease,brief,cancel);NexusSpecialistDelivery verified=pair;
            String text="Exact signed delivery verified · "+pair.media.item.mime+"\n"+pair.media.item.bytes+" bytes · "+pair.media.item.sha+"\nThe actual media and accompanying signed receipt were checked. No local retention, quality acceptance or engine integration has been established.";
            owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()){verified.close();retire();return;}specialistPair=verified;
                new AlertDialog.Builder(owner).setTitle("Verified Nexus specialist delivery").setMessage(text)
                    .setNegativeButton("Done",(d,w)->retire()).setOnCancelListener(d->retire())
                    .setPositiveButton("Save to project folder",(d,w)->chooseSpecialistFolder()).show();});pair=null;
        }catch(Exception unavailable){failed("No exact matching media and signed receipt could be verified.");}finally{if(pair!=null)pair.close();}});
    }catch(Exception unavailable){retire();notice.accept("No exact Nexus specialist scope or plan receipt was returned.");}}
    private void chooseSpecialistFolder(){if(specialistPair==null||read==null){retire();return;}
        try{mode="export-specialist";pending=allocate.getAsInt();
            // Control's existing FolderDocuments writer uses only this exact
            // owner-selected tree. Do not select or persist a project path on the owner's behalf.
            owner.startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),pending);
        }catch(RuntimeException unavailable){pending=-1;retire();notice.accept("No writable project folder was selected.");}}
    private void exportSpecialist(Uri tree){
        NexusSpecialistDelivery pair=specialistPair;var lease=read;JSONObject brief=specialistBrief;
        if(pair==null||lease==null||brief==null){retire();return;}
        final boolean animation=NexusOperationalLibraryProtocol.REQUEST_ANIMATION_RESULT.equals(specialistMode);
        busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;
        work.execute(()->{try{
            FolderDocuments folder=new FolderDocuments(owner,tree);lease.requireCurrent(cancel);
            final long[] nextCheck={0};NexusVerifiedStream.Gate gate=()->{
                cancel.throwIfCanceled();if(!lease.current(cancel))throw new SecurityException("Nexus scope ended");
                long now=android.os.SystemClock.elapsedRealtime();if(now>=nextCheck[0]){
                    lease.requireCurrent(cancel);int required=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
                    if(owner.checkUriPermission(tree,android.os.Process.myPid(),android.os.Process.myUid(),required)!=android.content.pm.PackageManager.PERMISSION_GRANTED)throw new SecurityException("Project folder authority ended");nextCheck[0]=now+1000;
                }
            };
            NexusSpecialistProjectExport.Result saved=NexusSpecialistProjectExport.export(folder,folder.rootId,brief,pair,animation,gate);
            lease.requireCurrent(cancel);cancel.throwIfCanceled();
            owner.runOnUiThread(()->{boolean show=active.getAsBoolean()&&!cancel.isCanceled();retire();if(!show)return;
                new AlertDialog.Builder(owner).setTitle("Verified project delivery saved")
                    .setMessage("Folder: "+saved.rootName()+"\n"+saved.mediaName()+" and the original signed brief and delivery receipt. All three files were independently reopened and verified. No engine integration or artistic acceptance is claimed.")
                    .setNegativeButton("Done",null).setNeutralButton("Retain receipt in Control",(d,w)->retainSpecialistReceipt(folder,saved)).setPositiveButton("Open saved media",(d,w)->openSpecialist(folder,saved)).show();});
        }catch(Exception unavailable){failed("Project delivery was not verified. No existing file was overwritten; reselect the same folder to reuse any exact completed members, or choose another folder if a partial file remains.");}});
    }
    private void retainSpecialistReceipt(FolderDocuments folder,NexusSpecialistProjectExport.Result saved){if(pending())return;
        String project=saved.receipt().optString("project");if(project.isBlank()){notice.accept("The signed delivery has no project identity.");return;}
        new AlertDialog.Builder(owner).setTitle("Retain exact signed delivery receipt?")
            .setMessage("Save the exact signed receipt as an ordinary reviewed source in Control project "+project+". Media stays only in your selected project folder. This establishes no training, executable, editing or engine authority.")
            .setNegativeButton("Cancel",null).setPositiveButton("Retain receipt",(d,w)->{
                busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;
                work.execute(()->{try{
                    Uri exact=folder.checkedDocument(saved.rootId(),saved.receiptId());long length=saved.receipt().getLong("signedReceiptBytes");String expected=saved.receipt().getString("signedReceiptSha256");
                    ProjectSourceText.admitWholeSource(length);ByteArrayOutputStream retained=new ByteArrayOutputStream();
                    try(InputStream input=folder.read(saved.receiptId())){if(input==null)throw new java.io.IOException("Signed project receipt unavailable");NexusVerifiedStream.copy(input,retained,length,expected,cancel::throwIfCanceled);}
                    byte[] raw=retained.toByteArray();String text=java.nio.charset.StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT).onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(raw)).toString();
                    java.util.Arrays.fill(raw,(byte)0);cancel.throwIfCanceled();
                    JSONObject report=runtime.execute(new JSONObject().put("operation","source.acquire").put("project",project).put("retention","project")
                        .put("uri",exact.toString()).put("title","Nexus signed delivery · "+saved.receipt().getString("revision").substring(0,12)).put("revision",saved.receipt().getString("revision"))
                        .put("sha256",expected).put("content",text).put("analyze_source",false));
                    JSONObject receipt=report.getJSONObject("receipt");JSONArray affected=receipt.optJSONArray("affected");String id=report.optString("source_id");
                    NexusLibraryProtocol.require(!id.isBlank()&&expected.equals(report.opt("sha256"))&&"project".equals(report.opt("retention"))&&Boolean.TRUE.equals(receipt.opt("ok"))&&Boolean.TRUE.equals(receipt.opt("committed"))&&"source.put".equals(receipt.opt("kind"))&&affected!=null&&affected.length()==1&&id.equals(affected.opt(0)),"Exact project source retention receipt unavailable");
                    owner.runOnUiThread(()->{if(active.getAsBoolean()&&!cancel.isCanceled())notice.accept("Exact signed Nexus receipt retained in Control project "+project+". No media copied into project memory.");retire();});
                }catch(Exception uncertain){failed("Receipt retention could not be verified. Check the existing project source before repeating; the exported media remains unchanged.");}});
            }).show();}
    private void openSpecialist(FolderDocuments folder,NexusSpecialistProjectExport.Result saved){if(pending())return;busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;
        work.execute(()->{try{
            try(InputStream input=folder.read(saved.mediaId())){if(input==null)throw new java.io.IOException("Saved media unavailable");NexusVerifiedStream.verify(input,saved.receipt().getLong("mediaBytes"),saved.receipt().getString("mediaSha256"),cancel::throwIfCanceled);}
            Uri checked=folder.checkedDocument(saved.rootId(),saved.mediaId());cancel.throwIfCanceled();owner.runOnUiThread(()->{boolean show=active.getAsBoolean()&&!cancel.isCanceled();retire();if(!show)return;try{
                Intent view=new Intent(Intent.ACTION_VIEW).setDataAndType(checked,saved.mime()).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                owner.startActivity(Intent.createChooser(view,"Open verified project media"));
            }catch(RuntimeException unavailable){notice.accept("No compatible viewer is installed. The verified project file remains saved.");}});
        }catch(Exception changed){failed("Saved media changed or its exact project grant is unavailable. No viewer was opened.");}});}
    private void startScopedRead(int selection){if(pending())return;try{consent=selection==0?NexusOperationalLibraryClient.originalConsent(owner):selection==1?NexusOperationalLibraryClient.readConsent(owner):NexusOperationalLibraryClient.nativeRevisionConsent(owner);mode="read";pending=allocate.getAsInt();owner.startActivityForResult(consent.intent(),pending);}catch(Exception unavailable){pending=-1;notice.accept("The signed Nexus Library or its owner consent screen is unavailable.");}}
    void startWrite(String proposedProject){if(pending())return;EditText id=new EditText(owner);id.setSingleLine(true);id.setText(proposedProject==null||!proposedProject.matches("[A-Za-z0-9][A-Za-z0-9_-]{0,63}")?"General":proposedProject);
        new AlertDialog.Builder(owner).setTitle("Publish one signed Knowledge artifact to Nexus").setMessage("Select an existing signed native Asterion Knowledge file (K01–K07). Nexus will require its own owner-selected project and public signing trust. No overwrite or Library read access is granted.").setView(id).setNegativeButton("Cancel",null).setPositiveButton("Select signed file",(dialog,which)->{
            String value=id.getText().toString().trim();if(!value.matches("[A-Za-z0-9][A-Za-z0-9_-]{0,63}")){notice.accept("Enter a valid Nexus project ID.");return;}
            project=value;mode="select-write";pending=allocate.getAsInt();try{owner.startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION),pending);}catch(RuntimeException unavailable){pending=-1;notice.accept("No signed file picker is available.");}
        }).show();
    }
    boolean receive(int request,int result,Intent data){if(request!=pending)return false;pending=-1;String selected=mode;mode=null;if(result!=Activity.RESULT_OK||data==null){retire();return true;}
        if("read".equals(selected)){try{read=consent.acceptRead(data);consent=null;loadItems();}catch(Exception denied){notice.accept("Nexus did not return an exact current owner-selected read scope.");retire();}}
        else if("select-specialist".equals(selected)){Uri uri=data.getData();if(uri==null||!"content".equals(uri.getScheme())||(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)==0){retire();return true;}prepareSpecialist(uri);}
        else if("specialist".equals(selected)){receiveSpecialist(data);}
        else if("export-specialist".equals(selected)){Uri tree=data.getData();int required=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;if(tree==null||!"content".equals(tree.getScheme())||!android.provider.DocumentsContract.isTreeUri(tree)||(data.getFlags()&required)!=required){retire();notice.accept("No read/write project folder grant was returned.");return true;}exportSpecialist(tree);}
        else if("select-write".equals(selected)){Uri uri=data.getData();if(uri==null||!"content".equals(uri.getScheme())||(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)==0){notice.accept("No exact owner-selected native file was granted.");retire();}else prepareWrite(uri);}
        else if("write".equals(selected)){try{var lease=consent.acceptWrite(data);consent=null;publish(lease);}catch(Exception denied){notice.accept("Nexus did not return a current single-use owner write scope.");retire();}}return true;}
    private void loadItems(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;var lease=read;work.execute(()->{try{JSONArray items=lease.metadata(cancel);owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()){retire();return;}String[] labels=new String[items.length()];for(int i=0;i<labels.length;i++){JSONObject r=items.optJSONObject(i);labels[i]=r.optString("type")+" · "+r.optLong("bytes")+" bytes · "+r.optString("revision").substring(0,12);}new AlertDialog.Builder(owner).setTitle("Owner-selected Nexus sources").setItems(labels,(d,which)->choose(items.optJSONObject(which))).setNegativeButton("Close access",(d,w)->retire()).setOnCancelListener(d->retire()).show();});}catch(Exception unavailable){failed("The exact selected Nexus sources could not be verified.");}});}
    private void choose(JSONObject item){if(item==null||read==null){retire();return;}String mime=item.optString("mime");if("application/x-asterion".equals(mime)){openKnowledge(item);return;}if(!java.util.Set.of("text/plain","text/markdown","text/csv").contains(mime)&&!NexusObservedOriginalMedia.supports(mime)){streamChoice(item);return;}
        EditText question=new EditText(owner);question.setHint("Ask about the exact selected original");new AlertDialog.Builder(owner).setTitle("Ask about Nexus source").setMessage("Current owner-approved source only. The question and imported original will not be retained in project memory.").setView(question).setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setPositiveButton("Ask",(d,w)->{String q=question.getText().toString().trim();if(q.isEmpty()){retire();return;}ask(item,q);}).show();}
    private void streamChoice(JSONObject item){new AlertDialog.Builder(owner).setTitle("Read exact Nexus stream")
        .setMessage("The media has no compatible native analysis route here. Verify ranges directly or verify the entire source without creating a local copy.")
        .setItems(new String[]{"Verify first and final ranges","Verify entire source SHA-256"},(d,which)->stream(item,which==1))
        .setNegativeButton("Close access",(d,w)->retire()).setOnCancelListener(d->retire()).show();}
    private void stream(JSONObject item,boolean complete){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;var lease=read;
        work.execute(()->{try(var input=lease.openStream(item.getString("itemId"),item.getString("revision"),cancel)){
            String result;if(complete){long verified=input.verifyTo(null);result="Entire source verified: "+verified+" bytes · "+input.item.sha;}
            else{int n=(int)Math.min(input.item.bytes,65536);byte[] first=input.range(0,n);byte[] last=input.range(input.item.bytes-n,n);result="First and final exact Nexus ranges verified: "+first.length+" and "+last.length+" bytes. Full stream SHA was not independently read in Control.";}
            owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancel.isCanceled())new AlertDialog.Builder(owner).setTitle("Nexus scoped stream").setMessage(result+"\nNo local original was retained.").setPositiveButton("Done",null).show();retire();});
        }catch(Exception unavailable){failed("The requested exact stream could not be verified within the active consent scope.");}});}
    private void ask(JSONObject item,String question){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;var lease=read;work.execute(()->{try{JSONObject answer=NexusObservedOriginalMedia.supports(item.getString("mime"))?NexusObservedOriginalMedia.ask(owner,lease,item.getString("itemId"),item.getString("revision"),question,cancel,runtime::answerTextJob,runtime::execute):NexusOperationalAcquisition.askText(lease,item.getString("itemId"),item.getString("revision"),question,ProjectSourceText.readBudget(ProjectSourceText.availableHeap()),cancel,runtime::answerTextJob);JSONObject analysis=answer.optJSONObject("officeAnalysis"),source=answer.getJSONObject("sourceReceipt");String text=analysis!=null?analysis.getString("answer"):ControlCognitivePresentation.interaction(answer.getJSONObject("nativeResult")).text();owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancel.isCanceled())new AlertDialog.Builder(owner).setTitle("Nexus source answer").setMessage(text+"\n\nOriginal revision: "+source.optString("sourceRevision").substring(0,12)+" · transient, not retained.").setPositiveButton("Done",null).show();retire();});}catch(Exception unavailable){failed("The exact Nexus source or its transient native answer was not established.");}});}
    // Trusted local session only: generic runtime.execute intentionally refuses
    // caller-authored foundation.package operations. The exact verified lease
    // and fixed read-only helper alone construct the native package requests.
    private void openKnowledge(JSONObject item){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;var lease=read;
        work.execute(()->{try{NexusNativeKnowledgeSession opened=NexusNativeKnowledgeSession.open(lease,item.getString("itemId"),item.getString("revision"),cancel,NativeControlKernel::call);
            owner.runOnUiThread(()->{if(read!=lease||stop!=cancel||cancel.isCanceled()||!active.getAsBoolean()){closeKnowledge(opened);if(read==lease)retire();return;}busy=false;knowledge=opened;knowledgeSelection.clear();knowledgeCategories(opened);});
        }catch(Exception unavailable){knowledgeFailure(lease,cancel,"The exact native package could not be opened for read-only inspection.");}});
    }
    private static String recordKey(NexusNativeKnowledgeSession.Selection record){return record.kind()+"\n"+record.id();}
    private static String recordLabel(NexusNativeKnowledgeSession.Selection r){return r.kind()+" · "+r.id()+(r.type().isBlank()?"":" · "+r.type())+" · "+r.digest().substring(0,12);}
    private void knowledgeCategories(NexusNativeKnowledgeSession session){if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}
        new AlertDialog.Builder(owner).setTitle("Nexus native records · "+knowledgeSelection.size()+" selected\n"+session.identity())
            .setItems(new String[]{"Objects","Assertions","Relations","Mechanism definitions","Search actual typed fields","Review "+knowledgeSelection.size()+" selected records"},(d,w)->{if(w==5)reviewKnowledgeSelection(session);else if(w==4)selectKnowledgeSearchCategory(session);else browseKnowledge(session,NexusNativeKnowledgeSession.KINDS.get(w),null,8);})
            .setNegativeButton("Close access",(d,w)->retire()).setOnCancelListener(d->retire()).show();
    }
    private void selectKnowledgeSearchCategory(NexusNativeKnowledgeSession session){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}
        new AlertDialog.Builder(owner).setTitle("Search immutable native records").setItems(new String[]{"Objects","Assertions","Relations","Mechanism definitions"},(d,w)->knowledgeSearchForm(session,NexusNativeKnowledgeSession.KINDS.get(w))).setNegativeButton("Categories",(d,w)->knowledgeCategories(session)).setOnCancelListener(d->retire()).show();
    }
    private void knowledgeSearchForm(NexusNativeKnowledgeSession session,String kind){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}
        LinearLayout form=new LinearLayout(owner);form.setOrientation(LinearLayout.VERTICAL);form.setPadding(24,8,24,12);
        EditText path=new EditText(owner);path.setHint("Exact JSON Pointer, e.g. /payload/name");path.setText("/type");form.addView(path);
        String[] operators={"eq","ne","lt","le","gt","ge","present"};android.widget.Spinner operation=new android.widget.Spinner(owner);
        operation.setAdapter(new android.widget.ArrayAdapter<>(owner,android.R.layout.simple_spinner_dropdown_item,new String[]{"Equals (exact type)","Not equal (exact type)","Number less than","Number ≤","Number greater than","Number ≥","Observed value present"}));form.addView(operation);
        android.widget.Spinner literalType=new android.widget.Spinner(owner);literalType.setAdapter(new android.widget.ArrayAdapter<>(owner,android.R.layout.simple_spinner_dropdown_item,new String[]{"Exact text","Typed JSON value"}));form.addView(literalType);
        EditText literal=new EditText(owner);literal.setHint("Exact comparison value");form.addView(literal);
        AlertDialog editor=new AlertDialog.Builder(owner).setTitle("Typed search · "+kind)
            .setMessage("Search the exact native package fields using its existing predicate engine, not a keyword guess. A JSON Pointer addresses the original record value, for example /type, /payload/name or /ports/source. Numeric and text values retain their types; missing/unknown values do not match ordinary comparisons.")
            .setView(form).setNegativeButton("Categories",(d,w)->knowledgeCategories(session)).setPositiveButton("Review search",null).setOnCancelListener(d->retire()).create();editor.show();
        editor.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{if(knowledge!=session||!session.current()||!active.getAsBoolean()){editor.dismiss();retire();return;}try{
            NexusKnowledgePredicate predicate=NexusKnowledgePredicate.create(kind,path.getText().toString().strip(),operators[operation.getSelectedItemPosition()],literalType.getSelectedItemPosition()==0,literal.getText().toString());editor.dismiss();
            new AlertDialog.Builder(owner).setTitle("Run exact native field query?").setMessage(session.identity()+"\n"+predicate.summary()+"\n"+predicate.filter().toString(2)+"\n\nRead-only original record scan under the existing lease. Results can be selected individually. No content execution, signing, write or retention.")
                .setNegativeButton("Back",(d,w)->knowledgeSearchForm(session,kind)).setPositiveButton("Search actual records",(d,w)->browseKnowledgeSearch(session,predicate,null,64)).setOnCancelListener(d->retire()).show();
        }catch(Exception invalid){literal.setError(invalid.getMessage()==null?"Invalid exact typed predicate":invalid.getMessage());}});
    }
    private void browseKnowledgeSearch(NexusNativeKnowledgeSession session,NexusKnowledgePredicate predicate,JSONObject cursor,int pageSize){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}busy=true;var lease=read;CancellationSignal cancel=stop;
        work.execute(()->{try{NexusNativeKnowledgeSession.SearchPage page;
            try{page=session.search(predicate,cursor,pageSize);}catch(Exception limited){if(pageSize==1||!session.current()||!String.valueOf(limited.getMessage()).matches("(?is).*(E_LIMIT|E_RESOURCE|E_BUDGET).*"))throw limited;page=session.search(predicate,cursor,1);}
            NexusNativeKnowledgeSession.SearchPage result=page;owner.runOnUiThread(()->{if(read!=lease||stop!=cancel||knowledge!=session||!session.current()||!active.getAsBoolean()){if(read==lease)retire();return;}busy=false;chooseKnowledgeSearchRecords(session,result);});
        }catch(Exception unavailable){owner.runOnUiThread(()->{if(read!=lease||stop!=cancel||knowledge!=session)return;busy=false;if(!session.current()||!active.getAsBoolean()){retire();return;}notice.accept("The exact filtered page could not be established within this native grant. Existing selections are unchanged.");knowledgeCategories(session);});}});
    }
    private void chooseKnowledgeSearchRecords(NexusNativeKnowledgeSession session,NexusNativeKnowledgeSession.SearchPage page){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}
        var rows=page.matches();String[] labels=new String[rows.size()];boolean[] checked=new boolean[rows.size()];
        for(int i=0;i<rows.size();i++){var match=rows.get(i);var record=match.selected();labels[i]=recordLabel(record)+"\n"+page.predicate().path()+" = "+match.actualMatchedFieldPreview();checked[i]=record.equals(knowledgeSelection.get(recordKey(record)));}
        AlertDialog.Builder dialog=new AlertDialog.Builder(owner).setTitle("Native matches · "+page.predicate().summary()+(page.complete()?" · end of scan":" · partial scan"));
        if(rows.isEmpty())dialog.setMessage(page.complete()?"No exact matches in this final inspected page. Unleased content was not searched.":"No exact matches in this inspected page; more original records remain. Continue the same filter or return to categories.");
        else dialog.setMultiChoiceItems(labels,checked,(d,i,on)->{if(knowledge!=session||!session.current()||!active.getAsBoolean())return;var record=rows.get(i).selected();if(on)knowledgeSelection.put(recordKey(record),record);else knowledgeSelection.remove(recordKey(record));});
        dialog.setNegativeButton("Categories",(d,w)->knowledgeCategories(session)).setPositiveButton("Review selected",(d,w)->reviewKnowledgeSelection(session));
        if(!page.complete())dialog.setNeutralButton("Next filtered page",(d,w)->browseKnowledgeSearch(session,page.predicate(),page.next(),64));
        dialog.setOnCancelListener(d->retire()).show();
    }
    private void browseKnowledge(NexusNativeKnowledgeSession session,String kind,JSONObject cursor,int pageSize){if(knowledge!=session||!session.current()){retire();return;}busy=true;var lease=read;CancellationSignal cancel=stop;
        work.execute(()->{try{NexusNativeKnowledgeSession.Page page;try{page=session.page(kind,cursor,pageSize);}catch(Exception limited){if(pageSize==1||!session.current()||!String.valueOf(limited.getMessage()).matches("(?is).*(E_LIMIT|E_RESOURCE|E_BUDGET).*"))throw limited;page=session.page(kind,cursor,1);}NexusNativeKnowledgeSession.Page reviewed=page;
            owner.runOnUiThread(()->{if(read!=lease||stop!=cancel||knowledge!=session||!session.current()||!active.getAsBoolean()){if(read==lease)retire();return;}busy=false;chooseKnowledgeRecords(session,reviewed);});
        }catch(Exception unavailable){knowledgeFailure(lease,cancel,"The exact native record page is unavailable within the active read and memory grant.");}});
    }
    private void chooseKnowledgeRecords(NexusNativeKnowledgeSession session,NexusNativeKnowledgeSession.Page page){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}
        String[] labels=new String[page.records().size()];boolean[] checked=new boolean[labels.length];for(int i=0;i<labels.length;i++){var r=page.records().get(i);labels[i]=recordLabel(r);checked[i]=r.equals(knowledgeSelection.get(recordKey(r)));}
        AlertDialog.Builder dialog=new AlertDialog.Builder(owner).setTitle(page.kind()+" · exact records");
        if(labels.length==0)dialog.setMessage(page.complete()?"No records in this category.":"No records in this page; more remain.");
        else dialog.setMultiChoiceItems(labels,checked,(d,i,value)->{if(knowledge!=session||!session.current()||!active.getAsBoolean())return;var record=page.records().get(i);if(value)knowledgeSelection.put(recordKey(record),record);else knowledgeSelection.remove(recordKey(record));});
        dialog.setPositiveButton("Review selected",(d,w)->reviewKnowledgeSelection(session));
        if(!page.complete())dialog.setNeutralButton("Next page",(d,w)->browseKnowledge(session,page.kind(),page.next(),8));
        dialog.setNegativeButton("Categories",(d,w)->knowledgeCategories(session)).setOnCancelListener(d->retire()).show();
    }
    private void reviewKnowledgeSelection(NexusNativeKnowledgeSession session){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}
        if(knowledgeSelection.isEmpty()){notice.accept("Choose at least one original record across the available categories.");knowledgeCategories(session);return;}
        var records=java.util.List.copyOf(knowledgeSelection.values());String[] labels=records.stream().map(NexusOperationalPanel::recordLabel).toArray(String[]::new);boolean[] selected=new boolean[labels.length];java.util.Arrays.fill(selected,true);
        AlertDialog.Builder review=new AlertDialog.Builder(owner).setTitle(records.size()+" exact selected records").setMultiChoiceItems(labels,selected,(d,i,on)->selected[i]=on)
            .setPositiveButton("Ask about selected",(d,w)->{applyKnowledgeSelection(session,records,selected);if(knowledge==session)questionKnowledge(session,java.util.List.copyOf(knowledgeSelection.values()));})
            .setNegativeButton("Add more records",(d,w)->{applyKnowledgeSelection(session,records,selected);if(knowledge==session)knowledgeCategories(session);}).setOnCancelListener(d->retire());
        if(records.stream().anyMatch(x->"objects".equals(x.kind())||"relations".equals(x.kind())))review.setNeutralButton("Find linked records",(d,w)->{applyKnowledgeSelection(session,records,selected);if(knowledge==session)expandKnowledgeSelection(session);});
        review.show();
    }
    private void applyKnowledgeSelection(NexusNativeKnowledgeSession session,java.util.List<NexusNativeKnowledgeSession.Selection> records,boolean[] checked){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}for(int i=0;i<records.size();i++)if(!checked[i])knowledgeSelection.remove(recordKey(records.get(i)));
    }
    private void expandKnowledgeSelection(NexusNativeKnowledgeSession session){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}var selected=java.util.List.copyOf(knowledgeSelection.values());
        if(selected.stream().noneMatch(r->"objects".equals(r.kind())||"relations".equals(r.kind()))){notice.accept("Choose an actual object or relation before discovering neighboring records.");reviewKnowledgeSelection(session);return;}
        busy=true;var lease=read;CancellationSignal cancel=stop;work.execute(()->{try{var expansion=session.linked(selected);owner.runOnUiThread(()->{if(read!=lease||stop!=cancel||knowledge!=session||!session.current()||!active.getAsBoolean()){if(read==lease)retire();return;}busy=false;reviewLinkedKnowledge(session,expansion);});}
        catch(Exception unavailable){owner.runOnUiThread(()->{if(read!=lease||stop!=cancel||knowledge!=session)return;busy=false;if(!session.current()||!active.getAsBoolean()){retire();return;}notice.accept("The exact graph neighborhood could not be established within the current read grant. Existing selections are unchanged.");reviewKnowledgeSelection(session);});}});
    }
    private void reviewLinkedKnowledge(NexusNativeKnowledgeSession session,NexusNativeKnowledgeSession.Expansion expansion){
        if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}var records=expansion.records();String coverage=expansion.complete()?"Actual one-hop original native relations and local endpoint objects.":"Partial neighborhood: "+expansion.limitedRoots()+" traversal(s) reached the native page grant; "+expansion.unresolvedReferences()+" unsupported, missing or foreign endpoint reference(s). No absence beyond inspected records is established.";
        String[] labels=records.stream().map(NexusOperationalPanel::recordLabel).toArray(String[]::new);boolean[] checked=new boolean[labels.length];
        AlertDialog.Builder dialog=new AlertDialog.Builder(owner).setTitle("Linked original records").setMessage(coverage+"\nOnly explicitly selected records will enter the question.");
        if(labels.length==0)dialog.setMessage(coverage+"\nNo additional admitted records returned.");
        else {android.widget.LinearLayout view=new android.widget.LinearLayout(owner);view.setOrientation(android.widget.LinearLayout.VERTICAL);android.widget.TextView detail=new android.widget.TextView(owner);detail.setText(coverage+"\nSelect exact originals to add.");view.addView(detail);android.widget.ScrollView scroll=new android.widget.ScrollView(owner);android.widget.LinearLayout choices=new android.widget.LinearLayout(owner);choices.setOrientation(android.widget.LinearLayout.VERTICAL);for(int i=0;i<labels.length;i++){final int index=i;android.widget.CheckBox box=new android.widget.CheckBox(owner);box.setText(labels[i]);box.setOnCheckedChangeListener((v,on)->checked[index]=on);choices.addView(box);}scroll.addView(choices);int height=Math.min(owner.getResources().getDisplayMetrics().heightPixels/2,(int)(360*owner.getResources().getDisplayMetrics().density));view.addView(scroll,new android.widget.LinearLayout.LayoutParams(-1,height));dialog.setMessage(null).setView(view);}
        dialog.setPositiveButton("Add selected records",(d,w)->{if(knowledge!=session||!session.current()||!active.getAsBoolean()){retire();return;}for(int i=0;i<checked.length;i++)if(checked[i])knowledgeSelection.put(recordKey(records.get(i)),records.get(i));reviewKnowledgeSelection(session);}).setNegativeButton("Back",(d,w)->reviewKnowledgeSelection(session)).setOnCancelListener(d->retire()).show();
    }
    private void questionKnowledge(NexusNativeKnowledgeSession session,java.util.List<NexusNativeKnowledgeSession.Selection> records){if(knowledge!=session||!session.current()){retire();return;}if(records.isEmpty()){knowledgeCategories(session);return;}
        EditText question=new EditText(owner);question.setHint("Ask Control about these records");StringBuilder summary=new StringBuilder("The following exact record content will be used in a transient native conversation. No executable or external operation is authorized.\n");for(var r:records)summary.append("\n").append(recordLabel(r));
        new AlertDialog.Builder(owner).setTitle("Ask about native Knowledge").setMessage(summary.toString()).setView(question)
            .setNegativeButton("Back to selection",(d,w)->reviewKnowledgeSelection(session)).setOnCancelListener(d->retire()).setPositiveButton("Ask",(d,w)->{String q=question.getText().toString().trim();if(q.isEmpty()){reviewKnowledgeSelection(session);return;}askKnowledge(session,records,q);}).show();
    }
    private void askKnowledge(NexusNativeKnowledgeSession session,java.util.List<NexusNativeKnowledgeSession.Selection> records,String question){if(knowledge!=session||!session.current()){retire();return;}busy=true;var lease=read;CancellationSignal cancel=stop;
        work.execute(()->{try{JSONObject answer=session.ask(records,question,runtime::answerTextJob);String text=ControlCognitivePresentation.interaction(answer.getJSONObject("nativeResult")).text();JSONObject original=answer.getJSONObject("sourceReceipt");StringBuilder trace=new StringBuilder("\n\nOriginal package revision: "+original.getString("sourceRevision")+"\nOriginal package SHA-256: "+original.getString("sourceSha256")+"\nReviewed record digests:");JSONArray receipts=answer.getJSONArray("actualSelectedRecordReceipts");for(int i=0;i<receipts.length();i++){JSONObject r=receipts.getJSONObject(i);trace.append("\n").append(r.getString("recordKind")).append(" / ").append(r.getString("recordId")).append(" · ").append(r.getString("recordDigest"));}trace.append("\nSelected records only; no whole-package understanding, retention or execution established.");
            owner.runOnUiThread(()->{if(read!=lease||stop!=cancel||knowledge!=session||!session.current()||!active.getAsBoolean()){if(read==lease)retire();return;}busy=false;new AlertDialog.Builder(owner).setTitle("Native Knowledge answer").setMessage(text+trace).setPositiveButton("Done",null).show();retire();});
        }catch(Exception unavailable){knowledgeFailure(lease,cancel,"The selected record revision or exact transient native answer was not established.");}});
    }
    private void knowledgeFailure(NexusOperationalLibraryClient.ReadLease lease,CancellationSignal cancel,String text){owner.runOnUiThread(()->{if(read!=lease||stop!=cancel)return;busy=false;if(active.getAsBoolean()&&!cancel.isCanceled())notice.accept(text);retire();});}
    private void closeKnowledge(NexusNativeKnowledgeSession session){Thread cancel=new Thread(session::cancelNative,"cancel Nexus native Knowledge");cancel.setDaemon(true);cancel.start();try{work.execute(session::close);}catch(RuntimeException unavailable){Thread cleanup=new Thread(session::close,"retire Nexus native Knowledge");cleanup.setDaemon(true);cleanup.start();}}
    private void requireKnowledgeUri(Uri uri){if(uri==null||!"content".equals(uri.getScheme())||owner.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)throw new SecurityException("Current owner-selected Knowledge URI grant required");}
    private void prepareWrite(Uri uri){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;work.execute(()->{File candidate=null;try{requireKnowledgeUri(uri);candidate=File.createTempFile("nexus-knowledge-",".stage",owner.getCacheDir());MessageDigest sha=MessageDigest.getInstance("SHA-256");long bytes=0,nextStorageCheck=0;try(InputStream input=owner.getContentResolver().openInputStream(uri);FileOutputStream output=new FileOutputStream(candidate)){if(input==null)throw new java.io.IOException("Missing selected source");byte[] buffer=new byte[64*1024];for(;;){cancel.throwIfCanceled();int n=input.read(buffer);if(n<0)break;if(n==0||n>Long.MAX_VALUE-bytes)throw new java.io.IOException("Native Knowledge extent is not representable");
                    if(bytes>=nextStorageCheck){long usable=owner.getCacheDir().getUsableSpace();if(usable-Math.max(64L*1024*1024,usable/20)<n)throw new java.io.IOException("Insufficient private staging storage");nextStorageCheck=bytes>Long.MAX_VALUE-16L*1024*1024?Long.MAX_VALUE:bytes+16L*1024*1024;}bytes+=n;sha.update(buffer,0,n);output.write(buffer,0,n);java.util.Arrays.fill(buffer,0,n,(byte)0);}output.getFD().sync();}
            requireKnowledgeUri(uri);cancel.throwIfCanceled();JSONObject identity=NexusOperationalAcquisition.inspectPackageIdentity(candidate,NativeControlKernel::call);NexusOperationalLibraryProtocol.WriteRequest request=new NexusOperationalLibraryProtocol.WriteRequest(UUID.randomUUID().toString(),identity.getString("profile"),identity.getString("namespace"),identity.getString("revision"),bytes,NexusLibraryProtocol.hex(sha.digest()));staged=candidate;candidate=null;writeRequest=request;
            owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()){retire();return;}new AlertDialog.Builder(owner).setTitle("Review exact Knowledge publication").setMessage("Profile "+request.profile+" · revision "+request.revision.substring(0,12)+"\nProject ID: "+project+"\n\nNexus will show this exact project, file extent and SHA and ask you to select the public signing trust. Only one exact new signed package can be added; no overwrite or generic access.").setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setPositiveButton("Continue to Nexus consent",(d,w)->{try{consent=NexusOperationalLibraryClient.writeConsent(owner,request,project);mode="write";pending=allocate.getAsInt();owner.startActivityForResult(consent.intent(),pending);}catch(Exception unavailable){notice.accept("Nexus write consent unavailable.");retire();}}).show();});
        }catch(Exception invalid){if(candidate!=null)candidate.delete();failed("The selected file is not an exact supported native Knowledge package or could not be verified.");}});}
    private void publish(NexusOperationalLibraryClient.WriteLease lease){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;File file=staged;NexusOperationalLibraryProtocol.WriteRequest request=writeRequest;String ownerProject=project;work.execute(()->{try(lease){JSONObject receipt=lease.create(file,request,ownerProject,cancel);owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancel.isCanceled())new AlertDialog.Builder(owner).setTitle("Nexus Knowledge publication verified").setMessage("Project "+receipt.optString("projectId")+"\nCollection "+receipt.optString("collectionId")+"\nExact committed revision "+receipt.optString("revision")).setPositiveButton("Done",null).show();retire();});}catch(Exception unavailable){failed("No exact committed Nexus receipt was obtained. The create will not be replayed. Check the existing Nexus collection/approval before any new attempt.");}});}
    private void failed(String text){owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean())notice.accept(text);retire();});}
    void suspendActive(){if(knowledge!=null){retire();return;}if(busy&&stop!=null)stop.cancel();else if(read!=null&&pending<0)retire();}
    private void retire(){if(stop!=null)stop.cancel();NexusNativeKnowledgeSession opened=knowledge;knowledge=null;knowledgeSelection.clear();if(opened!=null)closeKnowledge(opened);if(specialistPair!=null){specialistPair.close();specialistPair=null;}stop=null;busy=false;if(read!=null)read.close();read=null;consent=null;mode=null;if(staged!=null)staged.delete();staged=null;writeRequest=null;project=null;specialistMode=null;specialistBrief=null;}
    @Override public void close(){pending=-1;retire();}
}
