package com.asterion.control;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/** Exact rectangular original CSV and one SQL statement. No numeric
 * coercion or formula execution: every source cell remains original text. */
final class ControlSqlTable {
    private ControlSqlTable(){}
    interface Gate{void check()throws Exception;}
    interface Row{void accept(List<String> cells)throws Exception;}
    private static final Set<String> EFFECTS=Set.of("attach","detach","pragma","create","drop","alter","insert","replace","update","delete","vacuum","reindex","analyze","begin","commit","rollback","savepoint","release","trigger");
    private static final Set<String> EXTERNAL=Set.of("load_extension","readfile","writefile","eval","edit","shell","fts3_tokenizer","zipfile","sqlar_compress","sqlar_uncompress");
    /** Single SELECT/WITH query, never a program of statements. Reject
     * extension/file functions and table-valued pragmas even if quoted. */
    static String query(String sql){
        if(sql==null||sql.isBlank()||sql.length()>65536||sql.indexOf(0)>=0)throw new IllegalArgumentException("Enter one SQL SELECT or WITH statement");
        boolean first=true,ended=false;int n=sql.length();
        for(int i=0;i<n;){
            char c=sql.charAt(i);if(Character.isWhitespace(c)){i++;continue;}if(ended)throw new IllegalArgumentException("Only one SQL statement is admitted");
            if(c==';'){ended=true;i++;continue;}
            if(c=='\''||c=='"'||c=='`'||c=='['){
                char end=c=='['?']':c;StringBuilder token=new StringBuilder();boolean closed=false;i++;
                while(i<n){char v=sql.charAt(i++);if(v==end){if(end!=']'&&i<n&&sql.charAt(i)==end){i++;token.append(v);continue;}closed=true;break;}token.append(v);}
                if(!closed||first)throw new IllegalArgumentException("Invalid SQL quoting");
                // SQLite also accepts quoted function identifiers.
                int next=i;while(next<n&&Character.isWhitespace(sql.charAt(next)))next++;
                if(next<n&&sql.charAt(next)=='('&&forbidden(token.toString()))throw new SecurityException("External SQL function not permitted");
                continue;
            }
            if(c=='-'&&i+1<n&&sql.charAt(i+1)=='-'||c=='/'&&i+1<n&&sql.charAt(i+1)=='*'||c==0)throw new SecurityException("SQL comments or embedded NUL are not admitted");
            if(Character.isLetter(c)||c=='_'){
                int start=i++;while(i<n&&(Character.isLetterOrDigit(sql.charAt(i))||sql.charAt(i)=='_'||sql.charAt(i)=='$'))i++;
                String token=sql.substring(start,i).toLowerCase(Locale.ROOT);
                if(first){if(!token.equals("select")&&!token.equals("with"))throw new SecurityException("Only SELECT and read-only WITH queries");first=false;}
                else if(EFFECTS.contains(token)){
                    // REPLACE is also an ordinary string function. Its use
                    // as a statement is excluded by the first token and
                    // query_only; only the function spelling is admitted.
                    int next=i;while(next<n&&Character.isWhitespace(sql.charAt(next)))next++;
                    if(!token.equals("replace")||next>=n||sql.charAt(next)!='(')throw new SecurityException("Non-read SQL operation not permitted");
                }
                if(forbidden(token))throw new SecurityException("External SQL function not permitted");
                continue;
            }
            if(first)throw new IllegalArgumentException("Enter a SELECT or WITH query");i++;
        }
        if(first)throw new IllegalArgumentException("Enter a SELECT or WITH query");
        return sql;
    }
    private static boolean forbidden(String value){String t=value.toLowerCase(Locale.ROOT);return EXTERNAL.contains(t)||t.startsWith("pragma_");}
    static String identifier(String name){return "\""+name.replace("\"","\"\"")+"\"";}
    static void records(String original,Gate gate,Row row)throws Exception{
        if(original==null||original.isEmpty())throw new IllegalArgumentException("Empty original CSV");
        int i=original.charAt(0)=='\ufeff'?1:0;List<String> cells=new ArrayList<>();StringBuilder cell=new StringBuilder();boolean quoted=false,closed=false,started=false;
        for(;i<original.length();i++){
            if((i&4095)==0)gate.check();char c=original.charAt(i);
            if(quoted){if(c=='"'){if(i+1<original.length()&&original.charAt(i+1)=='"'){cell.append('"');i++;}else{quoted=false;closed=true;}}else cell.append(c);continue;}
            if(c==','||c=='\r'||c=='\n'){
                cells.add(cell.toString());cell.setLength(0);started=false;closed=false;
                if(c!=','){if(c=='\r'&&i+1<original.length()&&original.charAt(i+1)=='\n')i++;gate.check();row.accept(List.copyOf(cells));cells.clear();}
                continue;
            }
            if(closed)throw new IllegalArgumentException("Unexpected text after a quoted CSV field");
            if(c=='"'){if(started)throw new IllegalArgumentException("Unexpected quote in original CSV");quoted=true;started=true;}
            else{cell.append(c);started=true;}
        }
        if(quoted)throw new IllegalArgumentException("Unclosed quoted CSV field");
        if(started||!cells.isEmpty()){cells.add(cell.toString());gate.check();row.accept(List.copyOf(cells));}
        gate.check();
    }
    static List<String> headers(List<String> row){
        Set<String> seen=new HashSet<>();
        if(row.isEmpty())throw new IllegalArgumentException("Missing CSV header");
        for(String name:row){
            if(name.isBlank()||name.indexOf(0)>=0||!seen.add(name.toLowerCase(Locale.ROOT)))throw new IllegalArgumentException("CSV header names must be distinct and nonempty");
        }
        return List.copyOf(row);
    }
    static String create(List<String> header){return "CREATE TABLE data ("+String.join(",",header.stream().map(h->identifier(h)+" TEXT").toList())+")";}
    static String insert(List<String> header){return "INSERT INTO data VALUES ("+String.join(",",java.util.Collections.nCopies(header.size(),"?"))+")";}
    static void csvRow(StringBuilder out,List<String> fields){
        for(int i=0;i<fields.size();i++){if(i>0)out.append(',');String v=fields.get(i);if(v!=null)out.append('"').append(v.replace("\"","\"\"")).append('"');}out.append("\r\n");
    }
}
