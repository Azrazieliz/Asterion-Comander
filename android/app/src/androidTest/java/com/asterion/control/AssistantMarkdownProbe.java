package com.asterion.control;

import android.content.Context;
import android.view.View;
import android.view.ViewGroup;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;

/** Call run(context) on the UI thread. Export is captured in memory; no clipboard or files. */
public final class AssistantMarkdownProbe {
    private static TextView find(View view,String text){
        if(view instanceof TextView label&&text.contentEquals(label.getText()))return label;
        if(view instanceof ViewGroup group)for(int i=0;i<group.getChildCount();i++){
            TextView found=find(group.getChildAt(i),text);
            if(found!=null)return found;
        }
        return null;
    }

    public static void run(Context context){
        String payload="prix,65.11\r\nécart,0.79\n\n```\r\nraw,A\\|B `x|y`\r\nfin,65.9  ";
        for(String nl:new String[]{"\r\n","\n"})for(boolean completed:new boolean[]{false,true}){
            String source="````csv"+nl+payload+nl+"````"+nl+"After: **65.11**"+nl;
            LinearLayout answer=new LinearLayout(context);
            var exports=new ArrayList<AssistantArtifact>();
            if(completed)AssistantMarkdown.render(context,answer,source,1,2,3,null,exports::add);
            else AssistantMarkdown.render(context,answer,source,1,2,3);
            if(find(answer,payload)==null||find(answer,"After: 65.11")==null)
                throw new AssertionError("Corrupt code or swallowed post-fence text");
            TextView save=find(answer,"Save file");
            if((save!=null)!=completed)throw new AssertionError("Unexpected export availability");
            if(save!=null){
                save.performClick();
                if(exports.size()!=1||!exports.get(0).verified(payload.getBytes(StandardCharsets.UTF_8)))
                    throw new AssertionError("Export includes fence, prose, or altered line endings");
            }
        }
        LinearLayout partial=new LinearLayout(context);
        AssistantMarkdown.render(context,partial,"```csv\r\n65.11\r\n",1,2,3,null,
            artifact->{throw new AssertionError("Exported an incomplete block");});
        if(find(partial,"Save file")!=null||find(partial,"65.11\r\n")==null)
            throw new AssertionError("Incomplete block data or action mismatch");

        for(String divider:new String[]{"| --- | --- |","|\t:---\t|\t---:\t|"}){
            LinearLayout answer=new LinearLayout(context);
            AssistantMarkdown.render(context,answer,
                "| Before | After |\n"+divider+"\n| - | - |\n| 65.11 | 65.9 |",1,2,3);
            ViewGroup table=(ViewGroup)((ViewGroup)answer.getChildAt(0)).getChildAt(0);
            if(table.getChildCount()!=3||find(table.getChildAt(1),"-")==null||
                find(table.getChildAt(2),"65.11")==null||find(table.getChildAt(2),"65.9")==null)
                throw new AssertionError("Missing placeholder row or visible Markdown divider");
        }
        LinearLayout answer=new LinearLayout(context);
        AssistantMarkdown.render(context,answer,
            "| A\\|B | Value |\n| --- | --- |\n| `x|y` | 65.11 |\nleft | end\\|\nFollowing `a|b`",1,2,3);
        ViewGroup table=(ViewGroup)((ViewGroup)answer.getChildAt(0)).getChildAt(0);
        String[][] expected={{"A|B","Value"},{"x|y","65.11"},{"left","end|"}};
        if(table.getChildCount()!=expected.length||find(answer,"Following a|b")==null)
            throw new AssertionError("A literal pipe continued a table");
        for(int i=0;i<expected.length;i++){
            ViewGroup row=(ViewGroup)table.getChildAt(i);
            if(row.getChildCount()!=2||find(row.getChildAt(0),expected[i][0])==null||
                find(row.getChildAt(1),expected[i][1])==null)
                throw new AssertionError("Literal pipe shifted a table value at row "+i);
        }
        LinearLayout arithmetic=new LinearLayout(context);
        AssistantMarkdown.render(context,arithmetic,"**2 * 3 = 6** then **65.11** and `**2*3**`",1,2,3);
        if(find(arithmetic,"2 * 3 = 6 then 65.11 and **2*3**")==null)
            throw new AssertionError("Multiplication disrupted bold boundaries or modified code");
    }
}
