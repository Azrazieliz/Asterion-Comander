"""Ordinary workspace navigation reuses the visible task, but never replays exact handoffs."""
from pathlib import Path
JAVA=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

def test_ordinary_chat_and_work_navigation_do_not_create_stacked_clones():
    chat=(JAVA/"AssistantActivity.java").read_text();main=(JAVA/"MainActivity.java").read_text();work=(JAVA/"ControlCognitionActivity.java").read_text()
    conversation=chat[chat.index('    static Intent conversationIntent('):chat.index('\n    }',chat.index('    static Intent conversationIntent('))+6]
    overview=work[work.index('    static Intent overviewIntent('):work.index('\n    }',work.index('    static Intent overviewIntent('))+6]
    for route in (conversation,overview):
        assert 'Intent.FLAG_ACTIVITY_REORDER_TO_FRONT|Intent.FLAG_ACTIVITY_SINGLE_TOP' in route
        assert 'FLAG_ACTIVITY_CLEAR_TOP' not in route and 'FLAG_ACTIVITY_CLEAR_TASK' not in route
        assert 'FLAG_ACTIVITY_NEW_TASK' not in route
    assert 'putExtra' not in conversation
    assert 'putExtra(OPEN_WORK_OVERVIEW,true)' in overview
    assert 'showPhoneAiChat(){startActivity(AssistantActivity.conversationIntent(this));}' in main
    assert 'showPhoneAiWork(){startActivity(ControlCognitionActivity.overviewIntent(this));}' in main
    assert 'page.dialog.dismiss();startActivity(ControlCognitionActivity.overviewIntent(this));' in chat
    assert 'button("Ask Asterion",()->startActivity(AssistantActivity.conversationIntent(this)))' in work
    action=work[work.index('    private void acceptWorkOverview('):work.index('\n    }',work.index('    private void acceptWorkOverview('))+6]
    assert 'incoming.removeExtra(OPEN_WORK_OVERVIEW)' in action and 'focusedWorker=null;focusedBundle=null;select("Work")' in action
    assert 'taskAction(' not in action and 'submit(' not in action and 'cancelTask(' not in action
    assert 'acceptWorkOverview(getIntent())' in work and 'acceptWorkOverview(incoming)' in work
    toolbar=chat[chat.index('View devices=iconControl('):chat.index('bar.addView(iconControl("menu"')]
    assert 'session.conversation.privateWindows()' in toolbar and 'unavailableInPrivateWindows.add(devices)' in toolbar
    assert 'new Intent(this,MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT|Intent.FLAG_ACTIVITY_SINGLE_TOP)' in toolbar
    # Original receipt/camera/result routes must not fold into generic reorder.
    assert 'new Intent(this,AssistantActivity.class).putExtra("shared_work_task",id)' in work
    assert 'new Intent(this,AssistantActivity.class).putExtra(AssistantActivity.FROM_ELYSIUM_CAMERA,true)' in work
    assert 'new Intent(this,ControlCognitionActivity.class).putExtra(FolderLocalOperation.REPOSITORY_RECEIPT_EXTRA,id)' in main
    assert 'opensLandingChat(getIntent(),b==null,isTaskRoot())' in main
