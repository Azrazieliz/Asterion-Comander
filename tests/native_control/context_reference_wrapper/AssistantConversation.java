package com.asterion.control;
// Host-only stub of the existing local conversation history record. The
// production reference adapter is compiled unmodified against this shape.
final class AssistantConversation {
    static final class Message{
        final String id,role,text,state;
        Message(String id,String role,String text,String state){this.id=id;this.role=role;this.text=text;this.state=state;}
    }
}
