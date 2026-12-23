package com.asterion.control;

/** One canonical identity syntax for the durable Work owner and every
 * exact reviewed reference to its tasks. A syntactically valid identifier
 * confers no source, project, revision or execution authority. */
final class ControlTaskIdentity {
    private ControlTaskIdentity(){}
    static boolean valid(String value){
        return value!=null&&!value.isEmpty()&&value.length()<=200&&value.matches("[A-Za-z0-9._:-]+");
    }
}
