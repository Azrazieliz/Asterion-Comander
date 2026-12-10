package com.asterion.control;

public final class AssistantDraftRecoveryTest {
    private static int assertions;
    private static void require(boolean passed,String check){assertions++;if(!passed)throw new AssertionError(check);}
    public static void main(String[] args){
        AssistantConversation original=new AssistantConversation(),other=new AssistantConversation();
        require(original.stillEmptyForRestore(0,0),"empty launch may restore encrypted record");
        String literal="  Projet — 日本語\n";
        original.replaceDraft(literal);
        require(original.recoverable()&&original.unsavedDraftChange(),"draft-only conversation is visible and dirty");
        require(other.draft().isEmpty(),"draft is not shared across conversations");
        require(!original.stillEmptyForRestore(0,0),"new typed draft beats deferred history read");
        original.replaceDraft("");
        require(!original.stillEmptyForRestore(0,0),"type then clear still defeats stale restore");
        original.restoreDraft(literal);
        require(original.draft().equals(literal)&&!original.unsavedDraftChange(),"encrypted readback preserves exact text without a spurious write");
        require(original.beginDraft("wrong")<0&&original.messages.isEmpty(),"stale submit cannot send or erase the draft");
        long tool=original.begin("Unrelated voice turn");
        require(original.draft().equals(literal),"non-composer turn preserves the draft");
        try{original.beginDraft(literal);throw new AssertionError("busy send accepted");}
        catch(IllegalStateException expected){require(original.draft().equals(literal),"busy rejection preserves draft");}
        require(original.update(tool,"done","completed"),"unrelated turn completed");
        long accepted=original.beginDraft(literal);
        require(accepted>tool&&original.draft().isEmpty()&&original.unsavedDraftChange(),"admitted send owns draft removal before persistence");
        require(original.messages.get(2).text.equals(literal.trim()),"preserve existing outer whitespace send semantics");
        require(original.beginDraft(literal)<0,"already accepted draft is not replayed");
        original.markDraftSaved(original.draftVersion()-1);
        require(original.unsavedDraftChange(),"older persistence receipt cannot retire a newer draft mutation");
        original.markDraftSaved(original.draftVersion());
        require(!original.unsavedDraftChange(),"exact persistence receipt retires mutation");
        other.replaceDraft("Original conversation only");
        require(other.fork().draft().isEmpty(),"revision fork cannot copy the original unsent draft");
        other.replaceDraft("");
        try{other.restoreDraft("x".repeat(AssistantConversation.MAX_DRAFT_CHARS+1));throw new AssertionError("oversized draft accepted");}
        catch(IllegalArgumentException expected){require(other.draft().isEmpty(),"oversized stored draft is rejected without partial restoration");}
        System.out.println("AssistantDraftRecovery: "+assertions+" assertions passed");
    }
}
