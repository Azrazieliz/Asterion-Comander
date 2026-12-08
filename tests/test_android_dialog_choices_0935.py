"""The owner must actually see native action rows, not a message-only dialog.

On Android, AlertDialog.Builder.setMessage() and setItems() compete for the
same content panel; the former hid app approvals and permission shortcuts.
"""
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]
JAVA=(ROOT/"android/app/src/main/java/com/asterion/control/MainActivity.java")

class VisibleNativeChoices(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        s=JAVA.read_text("utf8")
        cls.app=s.split("private void showAppIntegrationActions(",1)[1].split(
            "private void showPartnerEvidence(",1)[0]
        cls.permissions=s.split("private void showPermissionsHub()",1)[1].split(
            "private void openPermissionStep(",1)[0]

    def test_app_approval_rows_are_not_replaced_by_message(self):
        # One scrollable custom panel owns all visible rows and the app header.
        panel=self.app.split("LinearLayout content=v();pad(content,16,12);",1)[1].split(
            "private void showPartnerKnowledge(",1)[0]
        self.assertNotIn(".setMessage(",panel)
        self.assertIn("wide(content,top)",panel)
        self.assertIn("scroll.addView(content)",panel)
        self.assertIn(".setView(scroll)",panel)
        self.assertIn("settingRow(content,",panel)
        self.assertIn("actions[index],description,()->{",panel)
        self.assertIn("selectAction.accept(selected)",panel)
        self.assertIn("if(index==1&&!bridge||requiresBridge&&(!bridge||!approved))continue;",panel)
        self.assertIn("dialog.show()",panel)
        self.assertIn("Authorize native bridge",self.app)
        self.assertIn("AppBridge.approveLocally(this,pkg,!approved)",self.app)

    def test_permission_items_are_displayed_not_hidden(self):
        # The reconstructed permission workspace uses one explicit scrollable
        # view instead of competing AlertDialog message/list panels. Retain the
        # original behavioral gate, now including every row-to-action mapping.
        self.assertNotIn(".setMessage(",self.permissions)
        self.assertIn('setTitle("Permissions & access")',self.permissions)
        self.assertIn("ScrollView scroll=new ScrollView(this);scroll.addView(page);dialog.setView(scroll);dialog.show();",self.permissions)
        self.assertIn("LinearLayout row=clickableCard(()->{dialog.dismiss();openPermissionStep(index);});",self.permissions)
        self.assertIn("wide(page,row)",self.permissions)
        self.assertIn("row.setContentDescription",self.permissions)
        expected=("Remote touch","Screen sharing","Notifications","Microphone",
                  "Usage access","Battery restrictions","Install APK updates",
                  "WireGuard VPN","Android app settings","Developer options")
        for i,title in enumerate(expected):
            self.assertIn(f'permissionRow(page,dialog,{i},"{title}"',self.permissions)
        self.assertEqual(self.permissions.count("permissionRow(page,dialog,"),len(expected))
        self.assertIn("ControlPermissionMatrix.status(this)",self.permissions)
        self.assertIn('setPositiveButton("Refresh",(d,w)->showPermissionsHub())',self.permissions)

    def test_approval_confirmation_remains_owner_local(self):
        self.assertIn("if(!bridge)",self.app)
        self.assertIn("AppBridge.approveLocally(this,pkg,!approved)",self.app)
        self.assertIn("Authorize native bridge",self.app)
        self.assertIn("Android app settings",self.app)

if __name__=="__main__":
    unittest.main()
