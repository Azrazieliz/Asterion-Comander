"""Shared local credential manager: no plaintext review, stale account updates refused."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class PasswordManagerTests(unittest.TestCase):
    def test_local_password_quality(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"QualityProof.java"
            runner.write_text('''
package com.asterion.control;
class QualityProof {
    static void same(String actual,String expected){if(!actual.equals(expected))throw new AssertionError(actual);}
    public static void main(String[] args){
        same(ControlPasswordQuality.obviousWeakness("short","alice"),"Short password");
        same(ControlPasswordQuality.obviousWeakness("password1234!","alice"),"Common password pattern");
        same(ControlPasswordQuality.obviousWeakness("long-alice-123","alice@example.org"),"Includes account name");
        same(ControlPasswordQuality.obviousWeakness("abcdabcdabcd","other"),"Repeated password pattern");
        same(ControlPasswordQuality.obviousWeakness("m9X?Vy5#JA2!8rB4W","alice"),"");
    }
}
''')
            subprocess.run([javac,"-d",work,runner,SRC/"ControlPasswordQuality.java"],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.QualityProof"],check=True,timeout=15)

    def test_shared_vault_identity_and_secret_free_summary(self):
        source=(SRC/"ControlPasswordVault.java").read_text()
        review=source[source.index("record AccountSummary("):source.index("private record AccountReview(")]
        self.assertNotIn("String password",review)
        assess=source[source.index("static List<AccountSummary> reviewAccounts("):source.index("static boolean replaceReviewed(")]
        self.assertIn("requireAccess(c)",assess)
        self.assertIn("itemKey(origin,username)",assess)
        self.assertIn("digest.update(salt)",assess)
        self.assertIn("java.util.Arrays.fill(secret,(byte)0)",assess)
        self.assertIn("occurrences.get(row.fingerprint)>1",assess)
        self.assertIn("occurrences.clear();reviewed.clear()",assess)
        mutate=source[source.index("private static boolean mutateReviewed("):source.index("/** Local UI only, after a fresh Android credential confirmation.")]
        self.assertIn("!revision(sealed).equals(reviewed.revision)",mutate)
        self.assertIn("!reviewed.username.equals(value.getString(\"username\"))",mutate)
        self.assertLess(mutate.index("requireAccess(c)"),mutate.index("prefs.edit()"))
        self.assertIn("editor.putString(id,encrypt(value.toString()))",mutate)
        self.assertIn("editor.commit()",mutate)
        browser=(SRC/"BrowserActivity.java").read_text()
        self.assertIn('if(VAULT_MANAGER_SCOPE.equals(origin))showPasswordCenter();',browser)
        self.assertIn('incoming.removeExtra(EXTRA_OPEN_PASSWORDS)',browser)
        self.assertIn("ControlPasswordVault.reviewAccounts(this)",browser)
        self.assertIn("ControlPasswordVault.replaceReviewed(this,row,value)",browser)
        self.assertIn("ControlPasswordVault.removeReviewed(this,row)",browser)
        self.assertIn("guardPasswordDialog(page.dialog)",browser)
        self.assertIn("guardPasswordDialog(dialog,this::managePasswordAccountAllowed)",browser)

    def test_username_rename_is_same_scope_exact_revision_without_secret_ui(self):
        vault=(SRC/"ControlPasswordVault.java").read_text()
        rename=vault[vault.index("static RenameResult renameReviewed("):vault.index("/** Local UI only, after a fresh Android credential confirmation.")]
        self.assertIn("String origin=storedIdentity(reviewed.origin)",rename)
        self.assertIn("itemKey(origin,reviewed.username),newId=itemKey(origin,newUsername)",rename)
        self.assertIn("!revision(sealed).equals(reviewed.revision)",rename)
        self.assertIn("!reviewed.username.equals(value.getString(",rename)
        self.assertIn("value.put(\"username\",newUsername)",rename)
        self.assertNotIn('.put("password"',rename)
        self.assertNotIn("appApprovalKey",rename)
        self.assertNotIn("setAppAutofill",rename)
        self.assertLess(rename.index("prefs.contains(newId)"),rename.index("encrypt(value.toString())"))
        self.assertLess(rename.index("if(!sealed.equals(prefs.getString(id,null)))"),rename.index("prefs.edit()"))
        self.assertIn("prefs.edit().remove(id).putString(newId,renamed)",rename)
        self.assertIn("prefs.edit().remove(newId).putString(id,sealed).commit()",rename)
        browser=(SRC/"BrowserActivity.java").read_text()
        editor=browser[browser.index("private void editReviewedUsername("):browser.index("private void confirmRemoveReviewedPassword(")]
        self.assertIn("ControlPasswordVault.renameReviewed(this,row,next)",editor)
        self.assertIn("RenameResult.TARGET_EXISTS",editor)
        self.assertIn("RenameResult.UNCHANGED",editor)
        self.assertIn("username.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO)",editor)
        self.assertIn("username.setSaveEnabled(false)",editor)
        self.assertIn('dialog.setOnDismissListener(d->username.setText(""))',editor)
        self.assertIn("FLAG_SECURE",editor)
        self.assertIn("guardPasswordDialog(dialog,valid)",editor)
        self.assertNotIn("ControlPasswordVault.accounts(",editor)
        self.assertNotIn("ControlPasswordVault.appAccounts(",editor)
        self.assertNotIn("EditText password",editor)

    def test_site_vault_uses_reviewed_account_and_insert_only_save(self):
        vault=(SRC/"ControlPasswordVault.java").read_text()
        write=vault[vault.index("static boolean addNew("):vault.index("/** Android's owner-selected")]
        self.assertIn("saveCredential(context,url,username,password,true)",write)
        self.assertLess(write.index("if(insertOnly&&prefs.contains(id))return false"),write.index("encrypt(value.toString())"))
        self.assertIn("restore.putString(id,previous)",write)
        self.assertIn("restore.remove(id)",write)
        browser=(SRC/"BrowserActivity.java").read_text()
        site=browser[browser.index("private void showVault(){"):browser.index("private void showVaultArchive()")]
        self.assertIn("ControlPasswordVault.reviewAccounts(this)",site)
        self.assertIn("current()==tab",site)
        self.assertIn("tab.navigationEpoch==epoch",site)
        self.assertIn("document.equals(tab.committedUrl)",site)
        self.assertIn("origin.equals(verifiedActiveHttpsOrigin())",site)
        self.assertIn("reviewPasswordAccount(accounts.get(choice),valid,",site)
        self.assertIn("ControlPasswordVault.addNew(this,origin,user,secret)",site)
        self.assertNotIn("ControlPasswordVault.accounts(",site)
        self.assertNotIn("ControlPasswordVault.delete(",site)
        self.assertNotIn("ControlPasswordVault.save(",site)
        self.assertIn("dialog.setOnDismissListener(d->{password.setText(",site)
        self.assertIn("FLAG_SECURE",site)

if __name__=="__main__":unittest.main()
