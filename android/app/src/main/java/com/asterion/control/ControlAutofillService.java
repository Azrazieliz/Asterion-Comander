package com.asterion.control;

import android.app.assist.AssistStructure;
import android.content.ComponentName;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.service.autofill.AutofillService;
import android.service.autofill.Dataset;
import android.service.autofill.FillCallback;
import android.service.autofill.FillRequest;
import android.service.autofill.FillResponse;
import android.service.autofill.SaveCallback;
import android.service.autofill.SaveRequest;
import android.service.autofill.SaveInfo;
import android.text.InputType;
import android.view.View;
import android.view.ViewStructure;
import android.view.autofill.AutofillId;
import android.view.autofill.AutofillValue;
import android.widget.RemoteViews;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/** The Android system-approved Autofill service backed by one Control vault.
 * Browser forms are scoped to the real foreground HTTPS origin. Explicit
 * HTML forms, focus and password roles prevent mixing unrelated login fields
 * or inserting an existing password into a signup/change-password field. */
public final class ControlAutofillService extends AutofillService {
    private static final String STATE_ORIGIN="control_vault_origin",STATE_USER="control_vault_user_id",
        STATE_PASSWORDS="control_vault_password_ids",STATE_NEW="control_vault_new_password",
        STATE_SELECTED="control_vault_selected_account",STATE_CURRENT="control_vault_current_id",
        STATE_DATASETS="control_vault_dataset_ids",STATE_ACCOUNTS="control_vault_dataset_accounts";

    private static final class Inventory {
        final Set<String> domains=new HashSet<>();
        final List<BrowserCredentialFormPolicy.Group<AutofillId>> groups=new ArrayList<>();
        boolean invalidScheme;
        BrowserCredentialFormPolicy.Group<AutofillId> group(){
            BrowserCredentialFormPolicy.Group<AutofillId> group=new BrowserCredentialFormPolicy.Group<>();
            groups.add(group);return group;
        }
        private static String attribute(ViewStructure.HtmlInfo html,String name){
            if(html!=null&&html.getAttributes()!=null)for(android.util.Pair<String,String> pair:html.getAttributes())
                if(pair!=null&&name.equalsIgnoreCase(pair.first))return pair.second;
            return null;
        }
        void observe(AssistStructure.ViewNode view,String inherited,
                BrowserCredentialFormPolicy.Group<AutofillId> container,boolean embedded){
            if(view==null)return;
            String raw=view.getWebDomain();
            if(raw!=null&&!raw.isBlank()&&!"https".equalsIgnoreCase(view.getWebScheme()))invalidScheme=true;
            String domain=raw==null||raw.isBlank()?inherited:raw.toLowerCase(Locale.ROOT);
            if(domain!=null&&!domain.isEmpty())domains.add(domain);
            ViewStructure.HtmlInfo html=view.getHtmlInfo();
            String tag=html==null?null:html.getTag();
            // The same domain can have distinct forms. Explicit frame
            // descendants never contribute autofill destinations.
            boolean frame=embedded||"iframe".equalsIgnoreCase(tag)||"frame".equalsIgnoreCase(tag);
            BrowserCredentialFormPolicy.Group<AutofillId> group="form".equalsIgnoreCase(tag)&&!frame?group():container;
            AutofillId id=view.getAutofillId();
            if(!frame&&id!=null&&domain!=null&&!domain.isBlank()&&view.getVisibility()==View.VISIBLE){
                int input=view.getInputType();
                int variation=input&InputType.TYPE_MASK_VARIATION;
                boolean text=(input&InputType.TYPE_MASK_CLASS)==InputType.TYPE_CLASS_TEXT;
                String htmlType=attribute(html,"type");
                boolean password=text&&(variation==InputType.TYPE_TEXT_VARIATION_PASSWORD||
                    variation==InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD)||"password".equalsIgnoreCase(htmlType);
                boolean email=text&&(variation==InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS||
                    variation==InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS)||"email".equalsIgnoreCase(htmlType);
                BrowserCredentialFormPolicy.Role role=BrowserCredentialFormPolicy.classify(view.getAutofillHints(),
                    attribute(html,"autocomplete"),password,email);
                if(role!=BrowserCredentialFormPolicy.Role.NONE&&view.getAutofillType()==View.AUTOFILL_TYPE_TEXT){
                    if(view.isFocused())group.focused=true;
                    AutofillValue value=view.getAutofillValue();
                    group.add(new BrowserCredentialFormPolicy.Field<>(id,role,
                        value!=null&&value.isText()?value.getTextValue().toString():""));
                }
            }
            for(int i=0;i<view.getChildCount();i++)observe(view.getChildAt(i),domain,group,frame);
        }
        String exactOrigin(){
            if(invalidScheme||domains.size()!=1)return null;
            try{
                String origin=ControlPasswordVault.exactOrigin("https://"+domains.iterator().next());
                String real=BrowserActivity.verifiedActiveHttpsOrigin();
                return real!=null&&origin.equals(real)?origin:null;
            }catch(RuntimeException invalid){return null;}
        }
        List<BrowserCredentialFormPolicy.Form<AutofillId>> forms(){
            List<BrowserCredentialFormPolicy.Form<AutofillId>> result=new ArrayList<>();
            for(BrowserCredentialFormPolicy.Group<AutofillId> group:groups){
                BrowserCredentialFormPolicy.Form<AutofillId> form=group.form();
                if(form!=null)result.add(form);
            }
            return result;
        }
    }
    private static final class ReviewedForm {
        final String origin;
        final BrowserCredentialFormPolicy.Form<AutofillId> fields;
        ReviewedForm(String origin,BrowserCredentialFormPolicy.Form<AutofillId> fields){this.origin=origin;this.fields=fields;}
    }
    private Inventory parse(AssistStructure structure){
        if(structure==null)return null;
        ComponentName source=structure.getActivityComponent();
        if(source==null||!getPackageName().equals(source.getPackageName())||
            !BrowserActivity.class.getName().equals(source.getClassName()))return null;
        Inventory inventory=new Inventory();
        for(int i=0;i<structure.getWindowNodeCount();i++)
            inventory.observe(structure.getWindowNodeAt(i).getRootViewNode(),null,inventory.group(),false);
        return inventory;
    }
    private ReviewedForm latest(List<android.service.autofill.FillContext> contexts,Bundle saveReview){
        if(contexts==null||contexts.isEmpty())return null;
        Inventory inventory=parse(contexts.get(contexts.size()-1).getStructure());
        if(inventory==null)return null;
        String origin=inventory.exactOrigin();if(origin==null)return null;
        List<BrowserCredentialFormPolicy.Form<AutofillId>> forms=inventory.forms();
        BrowserCredentialFormPolicy.Form<AutofillId> selected;
        if(saveReview==null){
            long focusedGroups=inventory.groups.stream().filter(group->group.focused).count();
            if(focusedGroups>0&&(focusedGroups!=1||forms.stream().noneMatch(form->form.focused)))return null;
            selected=BrowserCredentialFormPolicy.select(forms);
        }else{
            if(!origin.equals(saveReview.getString(STATE_ORIGIN)))return null;
            boolean selectedAccount=saveReview.getBoolean(STATE_SELECTED,false);
            AutofillId username=saveReview.getParcelable(STATE_USER),current=saveReview.getParcelable(STATE_CURRENT);
            ArrayList<AutofillId> passwords=saveReview.getParcelableArrayList(STATE_PASSWORDS);
            if(passwords==null||!saveReview.containsKey(STATE_NEW)||
                (selectedAccount?current==null:username==null))return null;
            selected=null;
            for(BrowserCredentialFormPolicy.Form<AutofillId> candidate:forms)
                if(selectedAccount?candidate.bindsSelectedChange(current,passwords):
                    candidate.bindsSave(username,passwords,saveReview.getBoolean(STATE_NEW))){
                    if(selected!=null)return null;selected=candidate;
                }
        }
        return selected==null?null:new ReviewedForm(origin,selected);
    }
    private RemoteViews presentation(String title){
        RemoteViews row=new RemoteViews(getPackageName(),android.R.layout.simple_list_item_1);
        row.setTextViewText(android.R.id.text1,title);return row;
    }
    private void saveInfo(FillResponse.Builder response,ReviewedForm form){
        var fields=form.fields;
        List<AutofillId> ids=fields.saveIds();
        SaveInfo.Builder save=new SaveInfo.Builder(SaveInfo.SAVE_DATA_TYPE_USERNAME|SaveInfo.SAVE_DATA_TYPE_PASSWORD,
            new AutofillId[]{fields.username.id,ids.get(0)});
        if(ids.size()>1)save.setOptionalIds(ids.subList(1,ids.size()).toArray(new AutofillId[0]));
        Bundle review=new Bundle();review.putString(STATE_ORIGIN,form.origin);
        review.putParcelable(STATE_USER,fields.username.id);
        review.putParcelableArrayList(STATE_PASSWORDS,new ArrayList<>(ids));
        review.putBoolean(STATE_NEW,!fields.newPasswords.isEmpty());
        response.setSaveInfo(save.build()).setClientState(review);
    }
    private void selectedChangeSaveInfo(FillResponse.Builder response,ReviewedForm form,
            ArrayList<String> datasetIds,ArrayList<String> usernames){
        var fields=form.fields;List<AutofillId> ids=fields.saveIds();
        SaveInfo.Builder save=new SaveInfo.Builder(SaveInfo.SAVE_DATA_TYPE_PASSWORD,
            new AutofillId[]{fields.current.id,ids.get(0)});
        if(ids.size()>1)save.setOptionalIds(ids.subList(1,ids.size()).toArray(new AutofillId[0]));
        Bundle review=new Bundle();review.putString(STATE_ORIGIN,form.origin);
        review.putBoolean(STATE_SELECTED,true);review.putBoolean(STATE_NEW,true);
        review.putParcelable(STATE_CURRENT,fields.current.id);
        review.putParcelableArrayList(STATE_PASSWORDS,new ArrayList<>(ids));
        review.putStringArrayList(STATE_DATASETS,datasetIds);
        review.putStringArrayList(STATE_ACCOUNTS,usernames);
        response.setSaveInfo(save.build()).setClientState(review);
    }
    private static String identifySelectedAccount(Bundle review,List<String> selections){
        return BrowserCredentialFormPolicy.selectedAccount(review.getStringArrayList(STATE_DATASETS),
            review.getStringArrayList(STATE_ACCOUNTS),selections);
    }
    @Override public void onFillRequest(FillRequest request,CancellationSignal signal,FillCallback callback){
        try{
            if(signal!=null&&signal.isCanceled()||!ControlPasswordVault.canAccess(this)){callback.onSuccess(null);return;}
            ReviewedForm form=latest(request.getFillContexts(),null);
            if(form==null){callback.onSuccess(null);return;}
            var fields=form.fields;
            FillResponse.Builder response=new FillResponse.Builder();
            boolean offered=fields.canIdentifyAccount();
            if(offered)saveInfo(response,form);
            boolean selectedChange=fields.canSelectAccountForChange();
            ArrayList<String> offeredIds=new ArrayList<>(),offeredAccounts=new ArrayList<>();
            if(fields.current!=null){
                List<ControlPasswordVault.Entry> entries=ControlPasswordVault.accounts(this,form.origin);
                for(ControlPasswordVault.Entry entry:entries){
                    if(signal!=null&&signal.isCanceled()){callback.onSuccess(null);return;}
                    Dataset.Builder row=new Dataset.Builder(presentation("Asterion Vault · "+entry.username));
                    if(fields.username!=null)row.setValue(fields.username.id,AutofillValue.forText(entry.username));
                    row.setValue(fields.current.id,AutofillValue.forText(entry.password));
                    if(selectedChange){
                        String id="control-account-"+java.util.UUID.randomUUID();
                        row.setId(id);offeredIds.add(id);offeredAccounts.add(entry.username);
                    }
                    response.addDataset(row.build());offered=true;
                    if(selectedChange){
                        // This explicit account-specific choice can generate
                        // and later save a new password even without a
                        // username field. The OS remembers the selected ID.
                        String id="control-account-change-"+java.util.UUID.randomUUID();
                        String password=ControlPasswordVault.generatePassword();
                        Dataset.Builder generated=new Dataset.Builder(presentation("Asterion Vault · Generate new password for "+entry.username));
                        generated.setId(id).setValue(fields.current.id,AutofillValue.forText(entry.password));
                        for(var field:fields.newPasswords)generated.setValue(field.id,AutofillValue.forText(password));
                        offeredIds.add(id);offeredAccounts.add(entry.username);
                        response.addDataset(generated.build());
                    }
                }
            }
            if(selectedChange&&!offeredIds.isEmpty())selectedChangeSaveInfo(response,form,offeredIds,offeredAccounts);
            // Only offer a generated password when the form identifies the
            // account that Android can later ask the owner to save.
            if(fields.canIdentifyAccount()&&!fields.newPasswords.isEmpty()){
                if(signal!=null&&signal.isCanceled()){callback.onSuccess(null);return;}
                String password=ControlPasswordVault.generatePassword();
                Dataset.Builder generated=new Dataset.Builder(presentation("Asterion Vault · Generate strong password"));
                for(var field:fields.newPasswords)generated.setValue(field.id,AutofillValue.forText(password));
                response.addDataset(generated.build());offered=true;
            }
            if(signal!=null&&signal.isCanceled()){callback.onSuccess(null);return;}
            // The actual owner-visible origin is rechecked immediately
            // before any credential datasets are returned to Android.
            if(!form.origin.equals(BrowserActivity.verifiedActiveHttpsOrigin())||!ControlPasswordVault.canAccess(this)){
                callback.onSuccess(null);return;
            }
            callback.onSuccess(offered?response.build():null);
        }catch(Exception unavailable){callback.onSuccess(null);}
    }
    @Override public void onSaveRequest(SaveRequest request,SaveCallback callback){
        try{
            Bundle review=request.getClientState();
            ReviewedForm form=review==null?null:latest(request.getFillContexts(),review);
            if(form==null||!form.origin.equals(BrowserActivity.verifiedActiveHttpsOrigin())){
                callback.onFailure("No matching reviewed HTTPS login");return;
            }
            if(review.getBoolean(STATE_SELECTED,false)){
                String account=identifySelectedAccount(review,request.getDatasetIds());
                String password=form.fields.selectedAccountNewPassword();
                if(account==null||password==null||!ControlPasswordVault.updateIfCurrent(this,form.origin,account,
                    form.fields.current.value,password)){
                    callback.onFailure("The selected account, current password or confirmation no longer matches");return;
                }
            }else{
                String password=form.fields.passwordToSave();
                if(password==null){callback.onFailure("No matching account, or new passwords differ");return;}
                // Android's Save UI is the owner's explicit authorization.
                ControlPasswordVault.save(this,form.origin,form.fields.username.value,password);
            }
            callback.onSuccess();
        }catch(Exception unavailable){callback.onFailure("Asterion Vault could not save this login");}
    }
}
