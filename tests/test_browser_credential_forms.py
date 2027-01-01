"""Credential role selection and OS save review across unfamiliar form shapes."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class BrowserCredentialFormsTest(unittest.TestCase):
    def test_actual_form_policy_current_new_focus_and_review(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"CredentialProof.java"
            runner.write_text('''
package com.asterion.control;
import java.util.*;
import static com.asterion.control.BrowserCredentialFormPolicy.Role.*;
class CredentialProof{
 static void check(boolean value){if(!value)throw new AssertionError();}
 static BrowserCredentialFormPolicy.Field<Integer> field(int id,BrowserCredentialFormPolicy.Role role,String value){
  return new BrowserCredentialFormPolicy.Field<>(id,role,value);
 }
 static BrowserCredentialFormPolicy.Group<Integer> group(BrowserCredentialFormPolicy.Field<Integer>... fields){
   var group=new BrowserCredentialFormPolicy.Group<Integer>();for(var field:fields)group.add(field);return group;
 }
 public static void main(String[] args){
  check(BrowserCredentialFormPolicy.classify(new String[]{"currentPassword"},null,true,false)==CURRENT_PASSWORD);
  check(BrowserCredentialFormPolicy.classify(new String[]{"password"},"section-one new-password",true,false)==NEW_PASSWORD);
  check(BrowserCredentialFormPolicy.classify(null,null,true,false)==GENERIC_PASSWORD);
  check(BrowserCredentialFormPolicy.classify(null,"email",false,true)==USERNAME);
  check(BrowserCredentialFormPolicy.classify(new String[]{"currentPassword","newPassword"},null,true,false)==NONE);
  var login=group(field(1,USERNAME,"alice"),field(2,GENERIC_PASSWORD,"old"));
  login.focused=true;var a=login.form();
  check(a.current.id==2&&a.passwordToSave().equals("old")&&a.newPasswords.isEmpty());
  var signup=group(field(10,USERNAME,"bob"),field(11,NEW_PASSWORD,"unique-new"),field(12,NEW_PASSWORD,"unique-new"));
  var b=signup.form();
  check(b.current==null&&b.passwordToSave().equals("unique-new")&&b.saveIds().equals(List.of(11,12)));
  check(BrowserCredentialFormPolicy.select(List.of(a,b))==a);
  login.focused=false;check(BrowserCredentialFormPolicy.select(List.of(login.form(),b))==null);
  signup.focused=true;check(BrowserCredentialFormPolicy.select(List.of(login.form(),signup.form())).username.id==10);
  var change=group(field(20,USERNAME,"alice"),field(21,CURRENT_PASSWORD,"old"),
    field(22,NEW_PASSWORD,"new"),field(23,NEW_PASSWORD,"new")).form();
  check(change.current.id==21&&change.passwordToSave().equals("new")&&change.saveIds().equals(List.of(22,23)));
  check(change.bindsSave(20,List.of(22,23),true)&&change.bindsSave(20,List.of(23,22),true));
  check(!change.bindsSave(10,List.of(22,23),true)&&!change.bindsSave(20,List.of(21),false));
  check(!change.bindsSave(20,List.of(22,22),true)&&!change.bindsSave(20,List.of(22,23),false));
  var mismatch=group(field(20,USERNAME,"alice"),field(21,CURRENT_PASSWORD,"old"),
    field(22,NEW_PASSWORD,"new"),field(23,NEW_PASSWORD,"different")).form();
  check(mismatch.passwordToSave()==null);
  var ambiguous=group(field(30,USERNAME,"alice"),field(31,GENERIC_PASSWORD,"maybe current"),field(32,NEW_PASSWORD,"new")).form();
  check(ambiguous.current==null&&!ambiguous.canIdentifyAccount()&&ambiguous.passwordToSave()==null);
  var explicit=group(field(40,USERNAME,"alice"),field(41,CURRENT_PASSWORD,"old"),field(42,GENERIC_PASSWORD,"unknown")).form();
  check(explicit.current.id==41&&!explicit.canIdentifyAccount());
  check(group(field(50,USERNAME,"alice"),field(51,GENERIC_PASSWORD,"a"),field(52,GENERIC_PASSWORD,"b")).form()==null);
  check(group(field(60,USERNAME,"alice"),field(60,NEW_PASSWORD,"new")).form()==null);
  var passwordOnly=group(field(70,CURRENT_PASSWORD,"known")).form();
  check(passwordOnly.current.id==70&&!passwordOnly.canIdentifyAccount());
  var noUserChange=group(field(80,CURRENT_PASSWORD,"old"),field(81,NEW_PASSWORD,"new"),field(82,NEW_PASSWORD,"new")).form();
  check(noUserChange.canSelectAccountForChange()&&noUserChange.selectedAccountNewPassword().equals("new"));
  check(noUserChange.bindsSelectedChange(80,List.of(81,82))&&!noUserChange.bindsSelectedChange(81,List.of(81,82)));
  check(group(field(80,CURRENT_PASSWORD,""),field(81,NEW_PASSWORD,"new")).form().selectedAccountNewPassword()==null);
  var ids=List.of("a-fill","a-change","b-fill");var names=List.of("alice","alice","bob");
  check("alice".equals(BrowserCredentialFormPolicy.selectedAccount(ids,names,List.of("a-fill","a-change"))));
  check(BrowserCredentialFormPolicy.selectedAccount(ids,names,List.of("a-fill","b-fill"))==null);
  check(BrowserCredentialFormPolicy.selectedAccount(ids,names,List.of("unknown"))==null);
 }
}
''')
            subprocess.run([javac,"-d",work,runner,SRC/"BrowserCredentialFormPolicy.java"],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.CredentialProof"],check=True,timeout=15)

    def test_production_autofill_uses_scoped_roles_and_os_review_state(self):
        service=(SRC/"ControlAutofillService.java").read_text()
        self.assertIn('domains.size()!=1',service)
        self.assertIn('origin.equals(real)',service)
        self.assertIn('BrowserActivity.class.getName().equals(source.getClassName())',service)
        self.assertIn('"iframe".equalsIgnoreCase(tag)',service)
        self.assertIn('"form".equalsIgnoreCase(tag)&&!frame?group():container',service)
        self.assertIn('BrowserCredentialFormPolicy.select(forms)',service)
        self.assertIn('ControlPasswordVault.accounts(this,form.origin)',service)
        self.assertIn('row.setValue(fields.current.id,AutofillValue.forText(entry.password))',service)
        self.assertIn('generated.setValue(field.id,AutofillValue.forText(password))',service)
        self.assertIn('fields.canIdentifyAccount()&&!fields.newPasswords.isEmpty()',service)
        self.assertIn('response.setSaveInfo(save.build()).setClientState(review)',service)
        self.assertIn('candidate.bindsSave(username,passwords,saveReview.getBoolean(STATE_NEW))',service)
        self.assertIn('Bundle review=request.getClientState()',service)
        self.assertIn('form.fields.passwordToSave()',service)
        self.assertIn('ControlPasswordVault.save(this,form.origin,form.fields.username.value,password)',service)
        self.assertIn('request.getDatasetIds()',service)
        self.assertIn('ControlPasswordVault.updateIfCurrent(this,form.origin,account',service)
        self.assertIn('generated.setId(id).setValue(fields.current.id,AutofillValue.forText(entry.password))',service)
        vault=(SRC/"ControlPasswordVault.java").read_text()
        update=vault[vault.index("static boolean updateIfCurrent("):vault.index("static List<Entry> accounts(")]
        self.assertIn("synchronized(LOCK)",update)
        self.assertIn("MessageDigest.isEqual(old,submitted)&&oldPassword.equals(expectedCurrent)",update)
        self.assertLess(update.index("if(!exact)return false;"),update.index("prefs.edit().putString(id,updated).commit()"))
        self.assertIn("prefs.edit().putString(id,sealed).commit()",update)
        self.assertNotIn('evaluateJavascript(',service)
        self.assertNotIn('android.util.Log.',service)

if __name__=="__main__":unittest.main()
