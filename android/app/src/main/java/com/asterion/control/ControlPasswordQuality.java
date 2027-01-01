package com.asterion.control;

import java.util.Locale;
import java.util.Set;

/** Small, offline screening for obvious problems, not a strength guarantee
 * or a breached-password database. No input is stored or transmitted. */
final class ControlPasswordQuality {
    private static final Set<String> COMMON=Set.of("password","passw0rd","qwerty","letmein","welcome","admin","changeme","iloveyou");
    private ControlPasswordQuality(){}
    static String obviousWeakness(String password,String username){
        if(password==null||password.codePointCount(0,password.length())<12)return "Short password";
        String folded=password.toLowerCase(Locale.ROOT);
        String letters=folded.replaceAll("[0-9!@#$%&*+_.?\\-]+","");
        if(COMMON.contains(letters))return "Common password pattern";
        String user=username==null?"":username.toLowerCase(Locale.ROOT);
        int at=user.indexOf('@');if(at>0)user=user.substring(0,at);
        if(user.length()>=5&&folded.contains(user))return "Includes account name";
        int[] points=folded.codePoints().toArray();
        for(int period=1;period<=Math.min(4,points.length/2);period++){
            boolean repeated=true;
            for(int i=period;i<points.length;i++)if(points[i]!=points[i%period]){repeated=false;break;}
            if(repeated)return "Repeated password pattern";
        }
        return "";
    }
}
