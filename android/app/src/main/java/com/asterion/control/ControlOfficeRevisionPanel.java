package com.asterion.control;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.os.CancellationSignal;
import android.provider.DocumentsContract;
import android.widget.EditText;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Arrays;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
import java.util.function.IntSupplier;

/** One explicit Office original selection and natural revision objective:
 * native source-derived plan -> owner review -> isolated candidate -> owner
 * selects a NEW output document. No scheduler, original overwrite or
 * formula/macro/link execution. Original bytes are volatile only. */
final class ControlOfficeRevisionPanel implements AutoCloseable{
    private final Activity owner;private final Executor work;private final IntSupplier allocate;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    private int pending=-1;private String mode,mime,sha,objective,root;private boolean generatedOriginal;private String generatedFilename;private BooleanSupplier generatedCurrent=()->true;private java.util.ArrayList<ReportArtifact> reportArtifacts;private ReportArtifact selectedReport;private final java.util.ArrayList<Uri> attemptedOutputs=new java.util.ArrayList<>();private record ReportArtifact(String filename,String mime,byte[] bytes){}private Uri originalUri;private byte[] original,candidate;private JSONObject plan;private JSONArray explicitDocxEdits;private JSONArray explicitStructuredEdits;private ControlStructuredOfficeEditPanel structuredEditor;private CancellationSignal stop;private boolean busy;
    ControlOfficeRevisionPanel(Activity owner,Executor work,IntSupplier allocate,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.owner=owner;this.work=work;this.allocate=allocate;this.active=active;this.notice=notice;this.runtime=runtime;}
    boolean pending(){return busy||pending>=0||original!=null;}
    void start(){if(pending())return;try{mode="select";pending=allocate.getAsInt();Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION).putExtra(Intent.EXTRA_MIME_TYPES,new String[]{ControlOfficeSourceProjection.XLSX,ControlOfficeSourceProjection.PPTX,ControlOfficeSourceProjection.DOCX});owner.startActivityForResult(intent,pending);}catch(RuntimeException unavailable){retire();notice.accept("No Office original picker is available.");}}
    boolean receive(int request,int result,Intent data){if(request!=pending)return false;pending=-1;String selected=mode;mode=null;if(result!=Activity.RESULT_OK||data==null||data.getData()==null){if("save".equals(selected)&&selectedReport!=null)retryReport("Export canceled. Other prepared files remain available.");else if("save".equals(selected)&&candidate!=null)retryRevision("Export canceled. The exact prepared revision remains available.");else retire();return true;}Uri uri=data.getData();
        if("select".equals(selected)){if(!"content".equals(uri.getScheme())||(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)==0){retire();notice.accept("No exact original Office source was granted.");return true;}load(uri);}
        else if("save".equals(selected)){if(!"content".equals(uri.getScheme())||(data.getFlags()&Intent.FLAG_GRANT_WRITE_URI_PERMISSION)==0||sameOriginal(uri)||!allowedOutput(uri)||!sourceCurrent()||attemptedOutputs.stream().anyMatch(prior->sameDocument(prior,uri))){String error="Choose a distinct new output document with read and write access, not the original or another selected output.";if(selectedReport!=null)retryReport(error);else if(candidate!=null)retryRevision(error);else{retire();notice.accept(error);}return true;}attemptedOutputs.add(uri);save(uri);}
        return true;
    }
    private static boolean sameDocument(Uri a,Uri b){if(a==null||b==null)return true;if(a.equals(b))return true;if(!java.util.Objects.equals(a.getAuthority(),b.getAuthority()))return false;try{return DocumentsContract.getDocumentId(a).equals(DocumentsContract.getDocumentId(b));}catch(RuntimeException unavailable){return true;/* cannot establish distinct output on same provider */}}
    private void load(Uri uri){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;work.execute(()->{try{
        String type=owner.getContentResolver().getType(uri);if(!ControlOfficeSourceProjection.ordinaryDocumentSupports(type)||owner.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)throw new SecurityException("ordinary Office source and current read permission required");
        byte[] raw;try(InputStream input=owner.getContentResolver().openInputStream(uri)){if(input==null)throw new java.io.IOException("no original stream");raw=ProjectSourceText.read(input);}cancel.throwIfCanceled();
        originalUri=uri;original=raw;mime=type;sha=NexusLibraryProtocol.hash(raw);root="owner-reviewed-office:"+sha;
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()||!sourceCurrent()){retire();return;}reviewOriginal();});
    }catch(Exception invalid){failed("The selected original Office package could not be read.");}});}
    /** The Chat owner previously verified the exact original generated carrier.
     * This isolated copy is never attached to a new conversation or published. */
    void startGenerated(AssistantArtifact artifact,String expectedSha,BooleanSupplier current)throws Exception{
        if(pending())throw new IllegalStateException("Office source review already active");
        if(artifact==null||!ControlOfficeSourceProjection.ordinaryDocumentSupports(artifact.mime)||current==null||!current.getAsBoolean()||!NexusLibraryProtocol.sha(expectedSha))throw new SecurityException("Current exact generated Office original required");
        generatedOriginal=true;generatedCurrent=current;generatedFilename=artifact.filename;busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;
        work.execute(()->{byte[] raw=null;try{checkSource(cancel);ProjectSourceText.admitWholeSource(artifact.size());raw=artifact.data();
            if(!expectedSha.equals(NexusLibraryProtocol.hash(raw)))throw new SecurityException("Generated Office bytes changed");checkSource(cancel);byte[] exact=raw;raw=null;
            owner.runOnUiThread(()->{if(stop!=cancel||cancel.isCanceled()||!active.getAsBoolean()||!sourceCurrent()){Arrays.fill(exact,(byte)0);if(stop==cancel)retire();return;}
                originalUri=null;original=exact;mime=artifact.mime;sha=expectedSha;root="owner-reviewed-office:"+sha;busy=false;reviewOriginal();});
        }catch(Exception|OutOfMemoryError invalid){if(raw!=null)Arrays.fill(raw,(byte)0);failed("The exact generated Office original could not be opened.");}});
    }
    private boolean sourceCurrent(){return generatedOriginal?generatedCurrent.getAsBoolean():originalUri==null||owner.checkUriPermission(originalUri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;}
    private void checkSource(CancellationSignal cancel)throws Exception{cancel.throwIfCanceled();if(!sourceCurrent())throw new SecurityException("Office original conversation or source revision changed");}
    private boolean sameOriginal(Uri output){return !generatedOriginal&&sameDocument(originalUri,output);}
    private boolean allowedOutput(Uri output){
        if(!DocumentsContract.isDocumentUri(owner,output)||owner.checkUriPermission(output,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)return false;
        return !generatedOriginal&&!ControlOfficeSourceProjection.DOCX.equals(mime)||ControlPrivateLabSkill.portableLocalDestination(output.getScheme(),output.getAuthority());
    }
    private Intent outputPicker(String type,String name){Intent i=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(type).addCategory(Intent.CATEGORY_OPENABLE).addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION|Intent.FLAG_GRANT_READ_URI_PERMISSION).putExtra(Intent.EXTRA_TITLE,name);if(generatedOriginal||ControlOfficeSourceProjection.DOCX.equals(mime))i.putExtra(Intent.EXTRA_LOCAL_ONLY,true);return i;}
    private void reviewOriginal(){if(original==null||!sourceCurrent()){retire();return;}if(ControlOfficeSourceProjection.DOCX.equals(mime)){reviewDocxRuns();return;}new AlertDialog.Builder(owner).setTitle("Review the original Office file").setItems(new String[]{ControlOfficeSourceProjection.XLSX.equals(mime)?"Edit exact workbook cells":"Edit exact slide text shapes","Analyze or describe a revision"},(d,w)->{if(w==0)reviewStructuredOriginal();else reviewOfficeObjective();}).setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).show();}
    private void reviewOfficeObjective(){explicitStructuredEdits=null;EditText input=new EditText(owner);input.setHint("Describe the change using the original table or slide text");
        new AlertDialog.Builder(owner).setTitle(generatedOriginal?"Revise the original generated Office file":"Analyze or revise the selected Office original").setMessage((generatedOriginal?generatedFilename+" · exact SHA-256 "+sha+"\nThe exact generated original remains unchanged and is not published.\n":"")+"Ask about original workbook records, request an analytical workbook or presentation, or describe a revision. Native Control derives source evidence before constructing an isolated candidate.").setView(input).setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setNeutralButton("Analyze original",(d,w)->{String text=input.getText().toString().trim();if(text.isEmpty()||original==null||!sourceCurrent()){retire();return;}objective=text;analyze();}).setPositiveButton("Prepare revision plan",(d,w)->{String text=input.getText().toString().trim();if(text.isEmpty()||original==null||!sourceCurrent()){retire();return;}objective=text;prepare();}).show();}
    private void reviewStructuredOriginal(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;work.execute(()->{try{
        objective="Review the exact original editable "+(ControlOfficeSourceProjection.XLSX.equals(mime)?"workbook cells":"presentation shapes");JSONObject observed=runtime.execute(request("cognition.integration.office.observe",raw,cancel).put("includeFormulaDerivation",false));checkSource(cancel);
        JSONObject model=observed.getJSONObject("model");boolean workbook=ControlOfficeSourceProjection.XLSX.equals(mime);
        if(!"asterion.control.conventional-office-observation/1".equals(observed.opt("schema"))||!"observed".equals(observed.opt("state"))||!sha.equals(observed.opt("originalSha256"))||!root.equals(observed.opt("originalSource"))||!mime.equals(observed.opt("mime"))||!Boolean.FALSE.equals(observed.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(observed.opt("externalEffectsAuthorized"))||!(workbook?"spreadsheet":"presentation").equals(model.opt("kind"))||model.optJSONArray(workbook?"worksheets":"slides")==null)throw new SecurityException("Exact native structured Office observation required");
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()||!sourceCurrent()){retire();return;}
            if(structuredEditor!=null)structuredEditor.close();structuredEditor=new ControlStructuredOfficeEditPanel(owner,model,()->active.getAsBoolean()&&sourceCurrent()&&!cancel.isCanceled(),notice,rows->{if(!active.getAsBoolean()||!sourceCurrent())return;explicitStructuredEdits=rows;objective="Apply exact owner-reviewed original "+(workbook?"workbook cell":"slide shape")+" edits";prepare();},this::retire);structuredEditor.open();
        });
    }catch(Exception|OutOfMemoryError unavailable){failed("Exact original editable cell or shape observation unavailable.");}});}
    /** A genuine formatting-preserving Word editor selects exact original
     * XML run identities; it never guesses which of two equal texts to change. */
    private void reviewDocxRuns(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;work.execute(()->{try{
        objective="Review the original Word main-body editable text runs";JSONObject observed=runtime.execute(request("cognition.integration.office.observe",raw,cancel));checkSource(cancel);
        JSONObject model=observed.getJSONObject("model");if(!"asterion.control.conventional-office-observation/1".equals(observed.opt("schema"))||!"observed".equals(observed.opt("state"))||!sha.equals(observed.opt("originalSha256"))||!root.equals(observed.opt("originalSource"))||!mime.equals(observed.opt("mime"))||!Boolean.FALSE.equals(observed.opt("externalRetrievalPerformed"))||!Boolean.FALSE.equals(observed.opt("externalEffectsAuthorized"))||!"document".equals(model.opt("kind"))||!NexusLibraryProtocol.sha(model.optString("originalMainPartSha256"))||!Boolean.FALSE.equals(model.opt("actualRenderedLayoutEstablished")))throw new SecurityException("exact native Word text-run observation required");
        JSONArray runs=model.getJSONArray("actualEditableTextRuns");if(runs.length()==0)throw new SecurityException("no editable ordinary Word text run");
        String[] labels=new String[runs.length()];java.util.HashSet<String> seen=new java.util.HashSet<>();for(int i=0;i<runs.length();i++){JSONObject row=runs.getJSONObject(i);String text=row.getString("originalText"),id=row.getInt("paragraphOrdinal")+"/"+row.getInt("runOrdinal");if(!seen.add(id)||!NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(row.opt("originalTextSha256")))throw new SecurityException("original Word text run changed");String preview=text.replaceAll("\\R"," ");int limit=Math.min(preview.length(),120);if(limit>0&&limit<preview.length()&&Character.isHighSurrogate(preview.charAt(limit-1)))limit--;labels[i]="Paragraph "+row.getInt("paragraphOrdinal")+" · run "+row.getInt("runOrdinal")+" — "+preview.substring(0,limit)+(limit<preview.length()?"…":"");}
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()||!sourceCurrent()){retire();return;}
            boolean[] chosen=new boolean[labels.length];
            AlertDialog picker=new AlertDialog.Builder(owner).setTitle("Choose the exact Word text runs to revise")
                .setMultiChoiceItems(labels,chosen,(d,i,on)->chosen[i]=on).setNegativeButton("Cancel",(d,w)->retire())
                .setOnCancelListener(d->retire()).setPositiveButton("Edit selected runs",null).create();
            picker.setOnShowListener(d->picker.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
                if(!active.getAsBoolean()||!sourceCurrent()){picker.dismiss();retire();return;}
                java.util.List<JSONObject> selected=new java.util.ArrayList<>();for(int i=0;i<chosen.length;i++)if(chosen[i])selected.add(runs.optJSONObject(i));
                if(selected.isEmpty()){notice.accept("Choose at least one exact original run.");return;}
                picker.dismiss();editDocxRuns(model,selected);
            }));picker.show();
        });
    }catch(Exception|OutOfMemoryError invalid){failed("No exact editable original Word text run could be established. Unsupported formatting, fields and tracked revision content remain unchanged.");}});}
    private void editDocxRuns(JSONObject model,java.util.List<JSONObject> runs){
        try{
            android.widget.LinearLayout fields=DesignSystem.vertical(owner);int pad=DesignSystem.dp(owner,16);fields.setPadding(pad,pad,pad,pad);
            fields.addView(DesignSystem.text(owner,"Edit the selected original runs. Leave a field unchanged to omit it. Each changed run retains its own formatting, and unselected text and package members are preserved in a new copy. No new line, macro, external object or original overwrite.",13,DesignSystem.MUTED,false));
            java.util.List<EditText> inputs=new java.util.ArrayList<>();
            for(JSONObject run:runs){
                fields.addView(DesignSystem.text(owner,"Paragraph "+run.getInt("paragraphOrdinal")+" · run "+run.getInt("runOrdinal"),15,DesignSystem.TEXT,true));
                String context=run.getString("originalParagraphText");int limit=Math.min(context.length(),240);
                if(limit>0&&limit<context.length()&&Character.isHighSurrogate(context.charAt(limit-1)))limit--;
                fields.addView(DesignSystem.text(owner,context.substring(0,limit)+(limit<context.length()?"…":""),12,DesignSystem.MUTED,false));
                EditText input=new EditText(owner);input.setSingleLine(true);input.setText(run.getString("originalText"));inputs.add(input);fields.addView(input);
            }
            android.widget.ScrollView scroll=new android.widget.ScrollView(owner);scroll.addView(fields);
            AlertDialog dialog=new AlertDialog.Builder(owner).setTitle("Revise "+runs.size()+" selected Word runs").setView(scroll)
                .setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setPositiveButton("Review changes",null).create();
            dialog.setOnShowListener(d->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{try{
                if(!active.getAsBoolean()||!sourceCurrent()){dialog.dismiss();retire();return;}
                JSONArray changes=new JSONArray();
                for(int i=0;i<runs.size();i++){
                    JSONObject run=runs.get(i);EditText input=inputs.get(i);String originalText=run.getString("originalText"),replacement=input.getText().toString();
                    if(replacement.equals(originalText))continue;
                    if(replacement.isEmpty()||replacement.contains("\n")||replacement.contains("\r")||replacement.contains("\t")||
                        !run.optBoolean("xmlSpacePreserved")&&!replacement.strip().equals(replacement)){input.setError("Use changed, nonempty single-line text within this run's whitespace scope.");return;}
                    changes.put(new JSONObject().put("paragraphOrdinal",run.getInt("paragraphOrdinal")).put("runOrdinal",run.getInt("runOrdinal"))
                        .put("originalMainPartSha256",model.getString("originalMainPartSha256")).put("expectedText",originalText)
                        .put("expectedTextSha256",run.getString("originalTextSha256")).put("replacementText",replacement));
                }
                if(changes.length()==0){notice.accept("Change at least one selected run.");return;}
                explicitDocxEdits=changes;objective="Replace "+changes.length()+" explicitly selected original Word text runs";
                dialog.dismiss();prepare();
            }catch(Exception invalid){retire();dialog.dismiss();notice.accept("The exact selected Word changes could not be established.");}}));
            dialog.show();if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        }catch(Exception invalid){retire();notice.accept("The exact selected Word runs are unavailable.");}
    }
    private JSONObject request(String operation,byte[] raw,CancellationSignal cancel)throws Exception{
        checkSource(cancel);if(!sha.equals(NexusLibraryProtocol.hash(raw)))throw new SecurityException("Exact Office original bytes changed");long grant=ProjectSourceText.availableHeap()/3,required=Math.multiplyExact((long)raw.length,32L);if(grant<required)throw new ProjectSourceText.ResourceLimit("original_office_revision_resources");
        JSONArray bytes=new JSONArray();for(int i=0;i<raw.length;i++){if((i&4095)==0)checkSource(cancel);bytes.put(raw[i]&255);}
        return new JSONObject().put("operation",operation).put("sourceRoot",root).put("sha256",sha).put("mime",mime).put("bytes",bytes).put("objective",objective)
            .put("grant",new JSONObject().put("memoryBytes",grant).put("work",Math.max(20_000_000L,Math.multiplyExact((long)raw.length,2048L))));
    }
    private boolean requestsAnalyticalFiles(){String l=objective.toLowerCase(java.util.Locale.ROOT);return java.util.regex.Pattern.compile("\\b(create|make|generate|prepare|build|produce)\\b").matcher(l).find()&&java.util.regex.Pattern.compile("\\b(spreadsheet|workbook|presentation|powerpoint|xlsx|pptx|slide deck)\\b").matcher(l).find();}
    private void analyze(){if(ControlOfficeSourceProjection.XLSX.equals(mime)&&requestsAnalyticalFiles()){prepareAnalyticalReport();return;}busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;work.execute(()->{try{
        JSONObject observed=ControlOfficeSourceProjection.XLSX.equals(mime)?ControlOfficeSourceProjection.analyzeSpreadsheet(root,raw,objective,runtime::execute,()->cancel.isCanceled()||!sourceCurrent()):null;
        String answer;
        if(observed!=null)answer=observed.getString("answer")+"\n\nExact original SHA-256: "+sha+". "+observed.getJSONArray("observationWitnesses").length()+" original source witnesses. "+(observed.optBoolean("formulaExecutionEstablished")?"Separate native pure formula derivation; no workbook macros or external objects executed.":"No formula execution.");
        else{var projection=ControlOfficeSourceProjection.observe(root,mime,raw,runtime::execute,()->cancel.isCanceled()||!sourceCurrent());String id="reviewed-office-analysis:"+UUID.randomUUID();JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",sha).put("sourceSha256",projection.textSha256()).put("kind","document").put("text",projection.text()).put("label","Owner-selected Office structural projection");
            JSONObject result=runtime.answerTextJob(new JSONObject().put("text",objective).put("language","auto").put("objectiveId",id).put("requestId",id).put("conversation_id",id).put("project","Control").put("reviewedSources",new JSONArray().put(source)),()->cancel.isCanceled()||!sourceCurrent());JSONObject grounding=result.optJSONObject("grounding"),reviewed=result.optJSONObject("reviewedEvidence");JSONArray receipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");JSONObject receipt=receipts==null||receipts.length()!=1?null:receipts.optJSONObject(0);
            if(!"volatile-history-disabled".equals(result.opt("retention"))||receipt==null||!root.equals(receipt.opt("sourceRoot"))||!sha.equals(receipt.opt("sourceRevision"))||!projection.textSha256().equals(receipt.opt("sourceSha256"))||grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))throw new SecurityException("exact Office source interpretation unavailable");answer=ControlCognitivePresentation.interaction(result).text()+"\n\nExact original SHA-256: "+sha+". Structural projection only.";}
        String display=answer;owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean()&&!cancel.isCanceled()&&sourceCurrent())new AlertDialog.Builder(owner).setTitle("Original Office analysis").setMessage(display).setPositiveButton("Done",null).show();retire();});
    }catch(Exception invalid){failed("The exact original Office analysis could not be completed. No source was modified.");}});}
    private void prepareAnalyticalReport(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;work.execute(()->{try{
        JSONObject result=runtime.execute(request("cognition.integration.office.report",raw,cancel));cancel.throwIfCanceled();
        if(!"asterion.control.original-office-analysis-deliverable/1".equals(result.opt("schema"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("originalModified")))throw new SecurityException("native source report not established");
        JSONObject analysis=result.getJSONObject("analysis");if("unresolved".equals(result.opt("state"))){failed("Control could not identify an unambiguous original calculation. "+analysis.optString("reason"));return;}
        if(!"candidate-produced".equals(result.opt("state"))||!sha.equals(result.opt("originalSha256"))||!root.equals(result.opt("originalSource"))||!objective.equals(analysis.opt("originalObjective"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("serviceReceiptsInvented")) )throw new SecurityException("exact original analytical result not established");
        ControlOfficeFormulaEvidence.validateAnalysis(analysis);
        JSONArray files=result.getJSONArray("artifacts");if(files.length()!=2)throw new SecurityException("expected editable workbook and presentation");java.util.ArrayList<ReportArtifact> available=new java.util.ArrayList<>();java.util.HashSet<String> seen=new java.util.HashSet<>();
        try{for(int j=0;j<files.length();j++){JSONObject file=files.getJSONObject(j);String type=file.getString("mime"),name=file.getString("filename");if(!ControlOfficeSourceProjection.supports(type)||!seen.add(type)||!("evidence-workbook.xlsx".equals(name)&&ControlOfficeSourceProjection.XLSX.equals(type)||"evidence-brief.pptx".equals(name)&&ControlOfficeSourceProjection.PPTX.equals(type)))throw new SecurityException("unexpected analytical artifact type or name");JSONArray arr=file.getJSONArray("bytes");if(arr.length()<=0||arr.length()>ProjectSourceText.availableHeap()/4)throw new ProjectSourceText.ResourceLimit("original_office_report_resources");byte[] bytes=new byte[arr.length()];available.add(new ReportArtifact(name,type,bytes));for(int i=0;i<bytes.length;i++){if((i&4095)==0)cancel.throwIfCanceled();int b=arr.getInt(i);if(b<0||b>255)throw new SecurityException("invalid artifact byte");bytes[i]=(byte)b;}if(!NexusLibraryProtocol.hash(bytes).equals(file.opt("sha256")))throw new SecurityException("native analytical artifact digest changed");}}catch(Exception invalid){for(var f:available)Arrays.fill(f.bytes(),(byte)0);throw invalid;}
        reportArtifacts=available;String answer=analysis.getString("answer")+"\n\nExact original source: "+sha+"\n"+analysis.getJSONArray("observationWitnesses").length()+" original source witnesses. "+(analysis.optBoolean("formulaExecutionEstablished")?"Includes separately recomputed native pure formula values, not saved workbook caches or macro execution.":"Native calculated results, no formula execution.");
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()||!sourceCurrent()){retire();return;}new AlertDialog.Builder(owner).setTitle("Analytical Office files prepared").setMessage(answer).setNegativeButton("Done",(d,w)->retire()).setOnCancelListener(d->retire()).setPositiveButton("Choose files to export",(d,w)->chooseReportExport()).show();});
    }catch(Exception invalid){failed("The original analytical deliverable could not be established. No source was modified.");}});}
    /** A report is an independent set of material artifacts. Canceling a
     * picker, failing a write or losing readback proof must not discard the
     * other artifacts or consume the selected candidate as completed. */
    private void retryReport(String message){
        if(!active.getAsBoolean()||!sourceCurrent()||reportArtifacts==null){retire();return;}
        busy=false;selectedReport=null;candidate=null;notice.accept(message);chooseReportExport();
    }
    private void chooseReportExport(){if(!sourceCurrent()||reportArtifacts==null||reportArtifacts.isEmpty()){retire();return;}String[] labels=reportArtifacts.stream().map(f->ControlOfficeSourceProjection.XLSX.equals(f.mime())?"Editable analytical workbook":"Editable analytical presentation").toArray(String[]::new);new AlertDialog.Builder(owner).setTitle("Export an analytical file").setItems(labels,(d,w)->{selectedReport=reportArtifacts.get(w);candidate=selectedReport.bytes();try{mode="save";pending=allocate.getAsInt();owner.startActivityForResult(outputPicker(selectedReport.mime(),"Control-"+sha.substring(0,8)+"-"+selectedReport.filename()),pending);}catch(RuntimeException unavailable){pending=-1;mode=null;retryReport("No new Office output location was selected. Prepared files remain available.");}}).setNegativeButton("Done",(d,w)->retire()).setOnCancelListener(d->retire()).show();}
    private void prepare(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;work.execute(()->{try{
        JSONObject req=request("cognition.integration.office.plan",raw,cancel);if(explicitDocxEdits!=null)req.put("explicitTextRunEdits",explicitDocxEdits);if(explicitStructuredEdits!=null)req.put("explicitStructuredEdits",explicitStructuredEdits);JSONObject result=runtime.execute(req);cancel.throwIfCanceled();JSONObject body=result.getJSONObject("body");String state=result.optString("state");
        if(!"asterion.control.office-owner-review-plan/1".equals(result.opt("schema"))||!sha.equals(body.opt("originalSha256"))||!root.equals(body.opt("sourceRoot"))||!objective.equals(body.opt("originalObjective"))||!mime.equals(body.opt("mime"))||!Boolean.TRUE.equals(result.opt("ownerReviewRequired"))||!Boolean.FALSE.equals(result.opt("candidateProduced"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!NexusLibraryProtocol.sha(result.optString("planSha256")))throw new SecurityException("native revised source plan not established");
        if(!"review-required".equals(state)){StringBuilder unresolved=new StringBuilder();JSONArray issues=body.optJSONArray("unresolvedObjectives");if(issues!=null)for(int i=0;i<issues.length();i++)unresolved.append(issues.getJSONObject(i).optString("reason")).append('\n');failed("Control could not identify an unambiguous original target. "+unresolved);return;}
        JSONArray edits=body.getJSONArray("edits");if(edits.length()==0||explicitDocxEdits!=null&&edits.length()!=explicitDocxEdits.length()||explicitStructuredEdits!=null&&!ControlCognitiveTasks.requestSha256(new JSONObject().put("edits",edits)).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("edits",explicitStructuredEdits))))throw new SecurityException("empty revision plan");
        StringBuilder preview=new StringBuilder("Exact original SHA-256: "+sha+"\n\n");
        for(int i=0;i<edits.length();i++){JSONObject edit=edits.getJSONObject(i);if(edit.has("cell"))preview.append(edit.getString("sheet")).append(" / ").append(edit.getString("cell")).append(": ").append(edit.get("expectedValue")).append(" → ").append(edit.get("replacement"));else if(edit.has("paragraphOrdinal")){if(explicitDocxEdits==null||!ControlCognitiveTasks.requestSha256(edit).equals(ControlCognitiveTasks.requestSha256(explicitDocxEdits.getJSONObject(i))))throw new SecurityException("explicit original Word edit changed");preview.append("Paragraph ").append(edit.getInt("paragraphOrdinal")).append(" / run ").append(edit.getInt("runOrdinal")).append(": ").append(edit.getString("expectedText")).append(" → ").append(edit.getString("replacementText"));}else preview.append("Slide ").append(edit.getString("slideId")).append(" / shape ").append(edit.getString("shapeId")).append(": ").append(edit.getString("expectedText")).append(" → ").append(edit.getString("replacementText"));preview.append('\n');}
        plan=result;owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()||!sourceCurrent()){retire();return;}new AlertDialog.Builder(owner).setTitle("Review the exact isolated Office revision").setMessage(preview+"\nOriginal remains unchanged. No external operation or formula execution."+(ControlOfficeSourceProjection.XLSX.equals(mime)?" Original formula caches are not recalculated. Use the resulting workbook's editor to recalculate.":"")).setNegativeButton("Cancel",(d,w)->retire()).setOnCancelListener(d->retire()).setPositiveButton("Construct candidate",(d,w)->construct()).show();});
    }catch(Exception invalid){failed("The native Office revision plan could not be established.");}});}
    private void construct(){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] raw=original;JSONObject reviewed=plan;work.execute(()->{try{
        checkSource(cancel);if(generatedOriginal){if(!sha.equals(NexusLibraryProtocol.hash(raw)))throw new SecurityException("Generated Office source changed");}else{byte[] current;try(InputStream input=owner.getContentResolver().openInputStream(originalUri)){if(input==null)throw new java.io.IOException("source retired");current=ProjectSourceText.read(input);}try{if(!sha.equals(NexusLibraryProtocol.hash(current))||!Arrays.equals(raw,current))throw new SecurityException("original Office source changed");}finally{Arrays.fill(current,(byte)0);}}
        JSONObject revision=request("cognition.integration.office.revise",raw,cancel).put("reviewedPlan",reviewed).put("edits",reviewed.getJSONObject("body").getJSONArray("edits"));if(explicitStructuredEdits!=null)revision.put("explicitStructuredEdits",explicitStructuredEdits);JSONObject result=runtime.execute(revision);checkSource(cancel);
        if(!"asterion.control.conventional-office-revision/1".equals(result.opt("schema"))||!"isolated-revision-created".equals(result.opt("state"))||!sha.equals(result.opt("originalSha256"))||!root.equals(result.opt("originalSource"))||!mime.equals(result.opt("mime"))||!Boolean.FALSE.equals(result.opt("originalModified"))||!Boolean.FALSE.equals(result.opt("formulaExecuted"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized")))throw new SecurityException("native isolated Office candidate not established");
        if(ControlOfficeSourceProjection.DOCX.equals(mime)){
            if(explicitDocxEdits==null||!Boolean.TRUE.equals(result.opt("allCandidatePackageMembersReopenedExact"))||
                !Boolean.TRUE.equals(result.opt("allUnselectedEditableRunsPreserved"))||!Boolean.FALSE.equals(result.opt("externalRetrievalPerformed"))||
                result.getJSONArray("changedParts").length()!=1||!explicitDocxEdits.getJSONObject(0).getString("originalMainPartSha256").equals(result.getJSONArray("changedParts").getJSONObject(0).opt("beforeSha256")))
                throw new SecurityException("Exact reopened Word package revision required");
            ControlDocxRevisionReceipt.verify(explicitDocxEdits,result.getJSONArray("actualVerifiedEditedRuns"));
        }
        if(explicitStructuredEdits!=null)ControlStructuredOfficeEditPanel.verify(explicitStructuredEdits,reviewed,result,ControlOfficeSourceProjection.XLSX.equals(mime));
        JSONArray bytes=result.getJSONArray("candidateBytes");if(bytes.length()>ProjectSourceText.availableHeap()/4)throw new ProjectSourceText.ResourceLimit("office_candidate_resource_not_admitted");byte[] artifact=new byte[bytes.length()];for(int i=0;i<artifact.length;i++){if((i&4095)==0)cancel.throwIfCanceled();int b=bytes.getInt(i);if(b<0||b>255)throw new SecurityException("invalid candidate byte");artifact[i]=(byte)b;}
        if(!NexusLibraryProtocol.hash(artifact).equals(result.opt("candidateSha256")))throw new SecurityException("candidate hash changed");candidate=artifact;
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean()||cancel.isCanceled()||!sourceCurrent()){retire();return;}chooseRevisionOutput();});
    }catch(Exception invalid){failed("An exact isolated native revision could not be constructed. The original was not changed.");}});}
    private void chooseRevisionOutput(){
        if(candidate==null||!active.getAsBoolean()||!sourceCurrent()){retire();return;}
        String extension=ControlOfficeSourceProjection.DOCX.equals(mime)?".docx":ControlOfficeSourceProjection.XLSX.equals(mime)?".xlsx":".pptx";
        try{mode="save";pending=allocate.getAsInt();owner.startActivityForResult(outputPicker(mime,"Control-revised-"+sha.substring(0,8)+extension),pending);}
        catch(RuntimeException unavailable){pending=-1;mode=null;retryRevision("No new Office output location was selected. The prepared revision remains available.");}
    }
    private void retryRevision(String issue){
        if(candidate==null||!active.getAsBoolean()||!sourceCurrent()){retire();return;}busy=false;
        new AlertDialog.Builder(owner).setTitle("Keep the exact prepared revision?")
            .setMessage(issue+"\nThe original remains unchanged. Choose a distinct new destination; a previously attempted file is never overwritten automatically.")
            .setNegativeButton("Discard prepared copy",(d,w)->retire()).setOnCancelListener(d->retire())
            .setPositiveButton("Choose another destination",(d,w)->chooseRevisionOutput()).show();
    }
    private void save(Uri output){busy=true;stop=new CancellationSignal();CancellationSignal cancel=stop;byte[] artifact=candidate;work.execute(()->{try{checkSource(cancel);if(sameOriginal(output)||!allowedOutput(output))throw new SecurityException("original overwrite forbidden");
        if(!generatedOriginal){try(InputStream current=owner.getContentResolver().openInputStream(originalUri)){ControlSelectedDocumentFingerprint.verify(current,sha,original.length,()->sourceCurrent(),cancel::isCanceled);}}
        try(OutputStream stream=owner.getContentResolver().openOutputStream(output,"wt")){if(stream==null)throw new java.io.IOException("output unavailable");for(int offset=0;offset<artifact.length;){checkSource(cancel);int n=Math.min(65536,artifact.length-offset);stream.write(artifact,offset,n);offset+=n;}stream.flush();}
        boolean reopened=false;try(InputStream stream=owner.getContentResolver().openInputStream(output)){if(stream!=null){NexusVerifiedStream.verify(stream,artifact.length,NexusLibraryProtocol.hash(artifact),()->checkSource(cancel));reopened=true;}}catch(Exception notObserved){}
        boolean verified=reopened;owner.runOnUiThread(()->{if(cancel.isCanceled()||!sourceCurrent()){retire();return;}if(active.getAsBoolean()&&verified)notice.accept("Office document saved and reopened with exact bytes. Original unchanged.");if(selectedReport!=null&&reportArtifacts!=null&&active.getAsBoolean()){if(verified){reportArtifacts.remove(selectedReport);Arrays.fill(selectedReport.bytes(),(byte)0);selectedReport=null;candidate=null;busy=false;chooseReportExport();}else retryReport("The selected file was written but its exact bytes could not be independently reopened. Choose a new location to retry, or export the other file.");}
            else if(!verified&&active.getAsBoolean())retryRevision("New Office document written, but exact readback could not be established.");else retire();});
    }catch(Exception invalid){owner.runOnUiThread(()->{if(selectedReport!=null&&reportArtifacts!=null&&active.getAsBoolean()&&!cancel.isCanceled()&&sourceCurrent())retryReport("Export failed. A partial new file may exist; choose a different location to retry. The original remains unchanged.");else if(candidate!=null&&active.getAsBoolean()&&!cancel.isCanceled()&&sourceCurrent())retryRevision("New output could not be verified. A partial new file may exist; no original Office file was overwritten.");
            else{if(active.getAsBoolean())notice.accept("New output could not be verified. No original Office file was overwritten.");retire();}});}});}
    private void failed(String text){owner.runOnUiThread(()->{if(active.getAsBoolean()&&sourceCurrent())notice.accept(text);retire();});}
    void suspendActive(){if(pending<0){if(busy&&stop!=null)stop.cancel();else retire();}}
    private void retire(){if(structuredEditor!=null){structuredEditor.close();structuredEditor=null;}if(stop!=null)stop.cancel();stop=null;busy=false;pending=-1;mode=null;if(original!=null)Arrays.fill(original,(byte)0);if(candidate!=null)Arrays.fill(candidate,(byte)0);if(reportArtifacts!=null)for(var f:reportArtifacts)Arrays.fill(f.bytes(),(byte)0);reportArtifacts=null;selectedReport=null;attemptedOutputs.clear();original=null;candidate=null;plan=null;explicitDocxEdits=null;explicitStructuredEdits=null;sha=null;root=null;objective=null;mime=null;originalUri=null;generatedOriginal=false;generatedFilename=null;generatedCurrent=()->true;}
    @Override public void close(){retire();}
}
