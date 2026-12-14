package com.asterion.control;

import android.content.Context;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.graphics.Typeface;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.text.style.StyleSpan;
import android.text.style.TypefaceSpan;
import android.text.style.URLSpan;
import android.text.method.LinkMovementMethod;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.TableLayout;
import android.widget.TableRow;
import android.widget.TextView;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Native Markdown rendering. No HTML/WebView script execution or remote image fetches. */
final class AssistantMarkdown {
    private static final String INLINE_CODE="`[^`]+`";
    // A single multiplication star belongs to the text; only a pair closes
    // bold. Consume the runs without backtracking across adjacent spans.
    private static final String BOLD="\\*\\*[^*]++(?:\\*[^*]++)*+\\*\\*";
    private static final Pattern INLINE=Pattern.compile("("+INLINE_CODE+"|"+BOLD+"|\\[[^]\\n]+\\]\\(https?://[^\\s)]+\\))");
    private static final Pattern CODE_OR_PIPE=Pattern.compile(INLINE_CODE+"|\\|");
    private AssistantMarkdown(){}
    // Splitting on LF leaves CR on a Windows line. Ignore it for Markdown
    // boundaries, but keep the original line endings inside copied code.
    private static String lineText(String[] lines,int at){
        String line=lines[at];
        return at+1<lines.length&&line.endsWith("\r")?line.substring(0,line.length()-1):line;
    }
    // A row needs a structural pipe. Skip complete inline-code spans intact;
    // outside code, an odd run of backslashes escapes only the next pipe.
    private static List<String> tableCells(String source){
        if(source.indexOf('|')<0)return List.of();
        String row=source.trim();
        Matcher token=CODE_OR_PIPE.matcher(row);
        List<String> cells=new ArrayList<>();
        StringBuilder cell=new StringBuilder();
        int start=0;boolean separator=false;
        while(token.find()){
            int pipe=token.start();
            if(row.charAt(pipe)!='|')continue;
            int slash=pipe;
            while(slash>start&&row.charAt(slash-1)=='\\')slash--;
            if((pipe-slash)%2==1)cell.append(row,start,pipe-1).append('|');
            else{
                separator=true;
                if(pipe>0)cells.add(cell.append(row,start,pipe).toString());
                cell.setLength(0);
            }
            start=token.end();
        }
        if(!separator)return List.of();
        if(start<row.length()||cell.length()>0||cells.isEmpty())
            cells.add(cell.append(row,start,row.length()).toString());
        return cells;
    }
    static void render(Context c,LinearLayout parent,String source,int text,int muted,int panel){
        render(c,parent,source,text,muted,panel,null,null);
    }
    static void render(Context c,LinearLayout parent,String source,int text,int muted,int panel,java.util.function.Consumer<String> send,java.util.function.Consumer<AssistantArtifact> export){
        render(c,parent,source,text,muted,panel,send,export,null);
    }
    static void render(Context c,LinearLayout parent,String source,int text,int muted,int panel,java.util.function.Consumer<String> send,java.util.function.Consumer<AssistantArtifact> export,AssistantInterfaceView.Host interactive){
        String[] lines=source.split("\n",-1);
        for(int at=0;at<lines.length;){
            String line=lineText(lines,at);
            if(line.startsWith("```")){
                int width=0;while(width<line.length()&&line.charAt(width)=='`')width++;
                String fence=line.substring(0,width),language=line.substring(width).trim();
                StringBuilder code=new StringBuilder();
                int first=++at;
                while(at<lines.length&&!lineText(lines,at).equals(fence)){
                    if(at>first)code.append('\n');
                    code.append(lines[at++]);
                }
                boolean closed=at<lines.length;
                if(closed){
                    // The separator before the closing fence is not payload.
                    if(code.length()>0&&code.charAt(code.length()-1)=='\r')code.setLength(code.length()-1);
                    at++;
                }
                if(interactive!=null&&closed&&width==3&&language.equals(AssistantInterface.FENCE)){
                    try{
                        String raw=AssistantStructured.singleBlock(source,AssistantInterface.FENCE);
                        add(parent,AssistantInterfaceView.render(c,AssistantInterface.parse(raw),text,muted,panel,interactive),8);
                        continue;
                    }catch(IllegalArgumentException|org.json.JSONException invalid){
                        add(parent,DesignSystem.text(c,"Interactive response unavailable: invalid layout or state.",12,muted,false),5);
                    }
                }
                if(send!=null&&closed&&width==3&&(language.equals(AssistantStructured.CHART)||language.equals(AssistantStructured.FORM))){
                    try{add(parent,AssistantStructuredView.render(c,AssistantStructured.parse(language,code.toString()),text,muted,panel,send),8);continue;}
                    catch(IllegalArgumentException invalid){
                        add(parent,DesignSystem.text(c,"Interactive response unavailable: invalid component data.",12,muted,false),5);
                    }
                }
                LinearLayout box=DesignSystem.vertical(c);box.setPadding(dp(c,12),dp(c,8),dp(c,12),dp(c,12));
                box.setBackground(DesignSystem.shape(c,panel,0,12));
                TextView copy=DesignSystem.text(c,language.isEmpty()?"Copy code":language+" · Copy",12,muted,true);
                copy.setMinHeight(dp(c,48));copy.setGravity(android.view.Gravity.CENTER_VERTICAL);
                String value=code.toString();copy.setOnClickListener(v->{
                    ((ClipboardManager)c.getSystemService(Context.CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("Code",value));});
                LinearLayout actions=DesignSystem.horizontal(c);
                actions.addView(copy,new LinearLayout.LayoutParams(0,-2,1));
                AssistantArtifact artifact=export!=null&&closed?AssistantArtifact.create(language,value):null;
                if(artifact!=null){
                    TextView save=DesignSystem.text(c,"Save file",14,text,true);save.setMinHeight(dp(c,48));
                    save.setGravity(android.view.Gravity.CENTER);save.setPadding(dp(c,12),0,dp(c,12),0);
                    DesignSystem.clickable(save,c,panel,muted,10);
                    save.setOnClickListener(v->export.accept(artifact));actions.addView(save);
                    if("text/csv".equals(artifact.mime)){
                        TextView table=DesignSystem.text(c,"Edit table",14,text,true);table.setMinHeight(dp(c,48));
                        table.setGravity(android.view.Gravity.CENTER);table.setPadding(dp(c,12),0,dp(c,12),0);
                        DesignSystem.clickable(table,c,panel,muted,10);
                        table.setOnClickListener(v->AssistantCsvEditor.open(c,artifact,export,text,muted,panel));
                        actions.addView(table);
                    }else if(artifact.editableText()){
                        TextView edit=DesignSystem.text(c,"Edit source",14,text,true);edit.setMinHeight(dp(c,48));
                        edit.setGravity(android.view.Gravity.CENTER);edit.setPadding(dp(c,12),0,dp(c,12),0);
                        DesignSystem.clickable(edit,c,panel,muted,10);
                        edit.setOnClickListener(v->AssistantTextEditor.open(c,artifact,export,text,muted));actions.addView(edit);
                    }
                }
                box.addView(actions);HorizontalScrollView scroll=new HorizontalScrollView(c);
                TextView body=DesignSystem.text(c,value,14,text,false);body.setTypeface(Typeface.MONOSPACE);body.setTextIsSelectable(true);
                scroll.addView(body);box.addView(scroll);add(parent,box,8);continue;
            }
            List<String> cells=at+1<lines.length&&line.contains("|")&&lines[at+1].trim().matches("\\|?\\s*:?-{3,}.*\\|.*")
                ?tableCells(line):List.of();
            if(!cells.isEmpty()){
                TableLayout table=new TableLayout(c);int row=0,divider=at+1;
                while(!cells.isEmpty()){
                    TableRow tr=new TableRow(c);
                    for(String cell:cells){
                        TextView v=DesignSystem.text(c,"",14,text,row==0);v.setText(inline(cell.trim()));
                        v.setTextIsSelectable(true);v.setPadding(dp(c,12),dp(c,10),dp(c,12),dp(c,10));
                        v.setBackground(DesignSystem.shape(c,panel,muted,0));tr.addView(v);
                    }table.addView(tr);row++;at++;
                    // Skip only the header divider, not placeholder rows.
                    if(at<lines.length&&at==divider&&lines[at].trim().matches("[| \\t:\\-]+"))at++;
                    cells=at<lines.length?tableCells(lines[at]):List.of();
                }
                HorizontalScrollView scroll=new HorizontalScrollView(c);scroll.addView(table);add(parent,scroll,8);continue;
            }
            if(line.isBlank()){at++;continue;}
            int heading=0;while(heading<line.length()&&line.charAt(heading)=='#')heading++;
            boolean isHeading=heading>0&&heading<=6&&line.length()>heading&&line.charAt(heading)==' ';
            if(isHeading)line=line.substring(heading+1);
            else if(line.startsWith("- ")||line.startsWith("* "))line="•  "+line.substring(2);
            else if(line.startsWith("> "))line="│  "+line.substring(2);
            TextView v=DesignSystem.text(c,"",isHeading?Math.max(17,25-heading*2):16,text,isHeading);
            v.setText(inline(line));v.setTextIsSelectable(true);v.setLineSpacing(dp(c,4),1);
            v.setMovementMethod(LinkMovementMethod.getInstance());add(parent,v,isHeading?14:5);at++;
        }
    }
    private static SpannableStringBuilder inline(String source){
        SpannableStringBuilder out=new SpannableStringBuilder();
        Matcher m=INLINE.matcher(source);
        int last=0;
        while(m.find()){
            out.append(source.substring(last,m.start()));String token=m.group();int start=out.length();
            if(token.startsWith("`")){out.append(token.substring(1,token.length()-1));out.setSpan(new TypefaceSpan("monospace"),start,out.length(),Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);}
            else if(token.startsWith("**")){out.append(token.substring(2,token.length()-2));out.setSpan(new StyleSpan(Typeface.BOLD),start,out.length(),Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);}
            else{int split=token.indexOf("](");out.append(token.substring(1,split));out.setSpan(new URLSpan(token.substring(split+2,token.length()-1)),start,out.length(),Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);}
            last=m.end();
        }out.append(source.substring(last));return out;
    }
    private static int dp(Context c,int n){return DesignSystem.dp(c,n);}
    private static void add(LinearLayout parent,android.view.View v,int margin){LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.topMargin=DesignSystem.dp(parent.getContext(),margin);parent.addView(v,p);}
}
