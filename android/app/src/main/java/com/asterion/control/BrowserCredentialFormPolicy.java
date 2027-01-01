package com.asterion.control;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/** Represent distinct login, signup and password-change forms. No secret is
 * included in a diagnostic string, and a new-password field is never a
 * destination for an existing saved password. */
final class BrowserCredentialFormPolicy {
    enum Role { NONE,USERNAME,CURRENT_PASSWORD,GENERIC_PASSWORD,NEW_PASSWORD }

    private BrowserCredentialFormPolicy(){}

    static Role classify(String[] hints,String autocomplete,boolean passwordInput,boolean emailInput){
        boolean user=false,current=false,next=false,generic=false;
        List<String> supplied=new ArrayList<>();
        if(hints!=null)for(String hint:hints)if(hint!=null)supplied.add(hint);
        if(autocomplete!=null)for(String token:autocomplete.split("\\s+"))supplied.add(token);
        for(String hint:supplied){
            switch(hint.toLowerCase(Locale.ROOT).replace("-","").replace("_","")){
                case "username","emailaddress","email" -> user=true;
                case "currentpassword" -> current=true;
                case "newpassword" -> next=true;
                case "password" -> generic=true;
            }
        }
        if(user&&(current||next||generic||passwordInput)||current&&next)return Role.NONE;
        if(next)return Role.NEW_PASSWORD;
        if(current)return Role.CURRENT_PASSWORD;
        if(generic||passwordInput)return Role.GENERIC_PASSWORD;
        if(user||emailInput)return Role.USERNAME;
        return Role.NONE;
    }

    static final class Field<I> {
        final I id;final Role role;final String value;
        Field(I id,Role role,String value){this.id=id;this.role=role;this.value=value==null?"":value;}
    }
    static final class Group<I> {
        private final Map<I,Field<I>> fields=new LinkedHashMap<>();
        boolean focused,ambiguous;
        void add(Field<I> field){
            Field<I> previous=fields.putIfAbsent(field.id,field);
            if(previous!=null&&(previous.role!=field.role||!previous.value.equals(field.value)))ambiguous=true;
        }
        Form<I> form(){
            Field<I> user=null,current=null;
            List<Field<I>> next=new ArrayList<>(),generic=new ArrayList<>();
            if(ambiguous)return null;
            for(Field<I> field:fields.values())switch(field.role){
                case USERNAME -> {if(user!=null)return null;user=field;}
                case CURRENT_PASSWORD -> {if(current!=null)return null;current=field;}
                case GENERIC_PASSWORD -> generic.add(field);
                case NEW_PASSWORD -> next.add(field);
                case NONE -> {}
            }
            boolean uncertain=false;
            if(current==null&&next.isEmpty()&&generic.size()==1)current=generic.get(0);
            else if(!generic.isEmpty())uncertain=true;
            // A generic password control alongside explicitly named current
            // or new fields may be a confirmation or a different secret.
            // Never disclose a saved password or claim a save for that
            // unidentified control. An explicit current field remains usable.
            if(current==null&&next.isEmpty())return null;
            return new Form<>(user,current,List.copyOf(next),focused,uncertain);
        }
    }
    static final class Form<I> {
        final Field<I> username,current;
        final List<Field<I>> newPasswords;
        final boolean focused,uncertainPasswordPurpose;
        Form(Field<I> username,Field<I> current,List<Field<I>> newPasswords,boolean focused,boolean uncertain){
            this.username=username;this.current=current;this.newPasswords=newPasswords;this.focused=focused;
            this.uncertainPasswordPurpose=uncertain;
        }
        List<Field<I>> saveFields(){return newPasswords.isEmpty()?(current==null?List.of():List.of(current)):newPasswords;}
        List<I> saveIds(){
            List<I> ids=new ArrayList<>();
            for(Field<I> field:saveFields())ids.add(field.id);
            return ids;
        }
        boolean canIdentifyAccount(){return username!=null&&!uncertainPasswordPurpose&&!saveFields().isEmpty();}
        boolean canSelectAccountForChange(){
            return username==null&&!uncertainPasswordPurpose&&current!=null&&
                current.role==Role.CURRENT_PASSWORD&&!newPasswords.isEmpty();
        }
        private String matchingSaveValue(){
            List<Field<I>> fields=saveFields();if(fields.isEmpty())return null;
            String chosen=fields.get(0).value;
            if(chosen.isBlank())return null;
            for(Field<I> field:fields)if(!chosen.equals(field.value))return null;
            return chosen;
        }
        String passwordToSave(){
            return canIdentifyAccount()&&!username.value.isBlank()?matchingSaveValue():null;
        }
        String selectedAccountNewPassword(){
            return canSelectAccountForChange()&&!current.value.isBlank()?matchingSaveValue():null;
        }
        private boolean sameSaveIds(List<I> ids){
            return ids!=null&&saveIds().size()==ids.size()&&
                new java.util.HashSet<>(saveIds()).equals(new java.util.HashSet<>(ids));
        }
        boolean bindsSelectedChange(I currentId,List<I> passwords){
            return canSelectAccountForChange()&&current.id.equals(currentId)&&sameSaveIds(passwords);
        }
        boolean bindsSave(I user,List<I> passwords,boolean newPassword){
            return canIdentifyAccount()&&username.id.equals(user)&&sameSaveIds(passwords)&&
                (!newPasswords.isEmpty())==newPassword;
        }
    }
    /** Android returns the IDs of datasets actually selected by its owner.
     * Multiple choices for one account agree; conflicting accounts do not. */
    static String selectedAccount(List<String> offered,List<String> accounts,List<String> selections){
        if(offered==null||accounts==null||offered.size()!=accounts.size()||selections==null||
            new java.util.HashSet<>(offered).size()!=offered.size())return null;
        String chosen=null;
        for(String selected:selections){
            int index=offered.indexOf(selected);
            if(index<0)continue;
            String account=accounts.get(index);
            if(account==null||account.isBlank()||chosen!=null&&!chosen.equals(account))return null;
            chosen=account;
        }
        return chosen;
    }
    static <I> Form<I> select(List<Form<I>> forms){
        Form<I> focused=null;
        for(Form<I> form:forms)if(form.focused){
            if(focused!=null)return null;
            focused=form;
        }
        if(focused!=null)return focused;
        return forms.size()==1?forms.get(0):null;
    }
}
