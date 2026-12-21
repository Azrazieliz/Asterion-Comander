package com.asterion.control;

/** Exact prose extraction for explicit local answer readback. A fenced payload
 * is not a spoken action, and an unclosed fence is never exposed. */
final class NativeReadbackText {
    private NativeReadbackText(){}
    static String prose(String source){
        if(source==null)return "";
        StringBuilder out=new StringBuilder(); char fence=0; int width=0;
        for(String line:source.split("\\R",-1)){
            String trimmed=line.stripLeading();
            char marker=trimmed.isEmpty()?0:trimmed.charAt(0);
            int run=0;
            if(marker=='`'||marker=='~')while(run<trimmed.length()&&trimmed.charAt(run)==marker)run++;
            if(fence!=0){
                if(marker==fence&&run>=width&&trimmed.substring(run).isBlank()){fence=0;width=0;}
                continue;
            }
            if(run>=3){fence=marker;width=run;continue;}
            out.append(line).append('\n');
        }
        return out.toString().strip();
    }
}
