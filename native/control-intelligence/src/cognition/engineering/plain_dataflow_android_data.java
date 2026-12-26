package __PACKAGE__;

import android.util.JsonReader;
import android.util.JsonToken;
import android.util.JsonWriter;
import java.io.*;
import java.nio.ByteBuffer;
import java.nio.charset.*;
import java.security.MessageDigest;
import java.util.*;

/** Reusable exact typed ingestion and scalar/row primitives. Original stages
 * are separate, generated Java methods, not interpreted op-code objects. */
final class FlowData {
    static final int MAX_BYTES=5*1024*1024,MAX_ROWS=10000;
    static final class Source {
        final String id,format;final Map<String,String> schema;
        Source(String id,String format,Map<String,String> schema){this.id=id;this.format=format;this.schema=schema;}
    }
    static final class Input {
        final Source source;final String name,sha256;final int bytes;final List<Map<String,Object>> rows;
        Input(Source source,String name,String sha,int bytes,List<Map<String,Object>> rows){this.source=source;this.name=name;this.sha256=sha;this.bytes=bytes;this.rows=rows;}
    }
    static Map<String,String> schema(String... entries){
        Map<String,String> out=new LinkedHashMap<>();for(int i=0;i<entries.length;i+=2)out.put(entries[i],entries[i+1]);return Collections.unmodifiableMap(out);
    }
    static Map<String,Object> row(){return new LinkedHashMap<>();}
    static Map<String,Object> copy(Map<String,Object> r){return new LinkedHashMap<>(r);}
    static void admitSize(List<?> rows) {if(rows.size()>MAX_ROWS)throw new IllegalArgumentException("Original local result exceeds row extent");}
    static Input read(InputStream stream,Source source,String name)throws Exception{
        ByteArrayOutputStream out=new ByteArrayOutputStream();byte[] buffer=new byte[16384];int n;
        while((n=stream.read(buffer))!=-1){if(Thread.currentThread().isInterrupted())throw new InterruptedIOException("Local input interrupted");if(out.size()+n>MAX_BYTES)throw new IOException("Original selected file exceeds local input extent");out.write(buffer,0,n);}
        byte[] bytes=out.toByteArray();String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();
        if(text.startsWith("\ufeff"))text=text.substring(1);
        List<Map<String,Object>> rows=source.format.equals("json")?parseJson(text):parseSeparated(text,source.format.equals("csv")?',':'\t');
        rows=normalize(rows,source.schema,!source.format.equals("json"));
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(bytes);StringBuilder pin=new StringBuilder();for(byte b:digest)pin.append(String.format(Locale.ROOT,"%02x",b&255));
        return new Input(source,name,pin.toString(),bytes.length,rows);
    }
    private static Object value(JsonReader reader,int depth,int[] count)throws IOException{
        if(depth>32||++count[0]>300000)throw new IOException("Original JSON structure exceeds local extent");
        switch(reader.peek()){
            case BEGIN_OBJECT:{Map<String,Object> o=row();reader.beginObject();while(reader.hasNext()){String k=reader.nextName();if(o.containsKey(k))throw new IOException("Duplicate original JSON field: "+k);o.put(k,value(reader,depth+1,count));}reader.endObject();return o;}
            case BEGIN_ARRAY:{List<Object> a=new ArrayList<>();reader.beginArray();while(reader.hasNext())a.add(value(reader,depth+1,count));reader.endArray();return a;}
            case STRING:return reader.nextString();
            case NUMBER:{String s=reader.nextString();try{if(!s.contains(".")&&!s.contains("e")&&!s.contains("E"))return Long.parseLong(s);double d=Double.parseDouble(s);if(!Double.isFinite(d))throw new NumberFormatException();return d;}catch(NumberFormatException e){throw new IOException("Original number exceeds supported signed integer or finite numeric extent");}}
            case BOOLEAN:return reader.nextBoolean();
            case NULL:reader.nextNull();return null;
            default:throw new IOException("Invalid original JSON data");
        }
    }
    @SuppressWarnings("unchecked") static List<Map<String,Object>> parseJson(String text)throws IOException{
        try(JsonReader r=new JsonReader(new StringReader(text))){r.setLenient(false);Object x=value(r,0,new int[]{0});if(r.peek()!=JsonToken.END_DOCUMENT||!(x instanceof List))throw new IOException("Original JSON input must be an array of records");
            List<Map<String,Object>> rows=new ArrayList<>();for(Object o:(List<?>)x){if(!(o instanceof Map))throw new IOException("Original JSON row is not a named object");rows.add((Map<String,Object>)o);admitSize(rows);}return rows;}
    }
    static List<Map<String,Object>> parseSeparated(String s,char delimiter)throws IOException{
        List<List<String>> records=new ArrayList<>();List<String> line=new ArrayList<>();StringBuilder cell=new StringBuilder();boolean quoted=false,closed=false,started=false;
        for(int i=0;i<s.length();i++){char ch=s.charAt(i);
            if(quoted){if(ch=='"'){if(i+1<s.length()&&s.charAt(i+1)=='"'){cell.append('"');i++;}else{quoted=false;closed=true;}}else cell.append(ch);continue;}
            if(closed&&ch!=delimiter&&ch!='\r'&&ch!='\n')throw new IOException("Unexpected content after quoted original field");
            if(ch=='"'&&!started){quoted=true;started=true;continue;}if(ch=='"')throw new IOException("Unexpected quote in original field");
            if(ch==delimiter||ch=='\r'||ch=='\n'){line.add(cell.toString());cell.setLength(0);started=false;closed=false;if(ch!=delimiter){if(ch=='\r'&&i+1<s.length()&&s.charAt(i+1)=='\n')i++;records.add(line);line=new ArrayList<>();if(records.size()>MAX_ROWS+1)throw new IOException("Original input exceeds row extent");}continue;}
            cell.append(ch);started=true;
        }
        if(quoted)throw new IOException("Unclosed quoted original field");if(!line.isEmpty()||cell.length()>0||started||closed){line.add(cell.toString());records.add(line);}
        if(records.isEmpty())throw new IOException("Original header missing");List<String> header=records.remove(0);if(header.isEmpty()||header.contains("")||new HashSet<>(header).size()!=header.size())throw new IOException("Original header missing or duplicated");
        List<Map<String,Object>> rows=new ArrayList<>();for(List<String> cells:records){if(cells.size()!=header.size())throw new IOException("Unexpected column count in original row "+(rows.size()+2));Map<String,Object> r=row();for(int i=0;i<header.size();i++)r.put(header.get(i),cells.get(i));rows.add(r);admitSize(rows);}return rows;
    }
    static Object normalized(Object v,String kind,boolean textual){
        boolean nullable=kind.startsWith("nullable-");if(nullable&&(v==null||textual&&"".equals(v)))return null;kind=kind.replaceFirst("^nullable-","");
        if(kind.equals("string")&&v instanceof String)return v;
        if(kind.equals("boolean")){if(v instanceof Boolean)return v;if(textual&&v instanceof String){String s=((String)v).toLowerCase(Locale.ROOT);if(s.equals("true")||s.equals("1"))return true;if(s.equals("false")||s.equals("0"))return false;}}
        if(kind.equals("integer")){if(v instanceof Long||v instanceof Integer)return ((Number)v).longValue();if(textual&&v instanceof String)try{return Long.parseLong(((String)v).trim());}catch(NumberFormatException ignored){}}
        if(kind.equals("number")){if(v instanceof Number&&Double.isFinite(((Number)v).doubleValue()))return v;if(textual&&v instanceof String)try{double x=Double.parseDouble(((String)v).trim());if(Double.isFinite(x))return x;}catch(NumberFormatException ignored){}}
        throw new IllegalArgumentException("Original "+kind+" field type or exact numeric extent rejected");
    }
    static List<Map<String,Object>> normalize(List<Map<String,Object>> rows,Map<String,String> schema,boolean textual){
        admitSize(rows);List<Map<String,Object>> result=new ArrayList<>();int i=0;for(Map<String,Object> r:rows){Map<String,Object> n=copy(r);i++;for(Map.Entry<String,String> f:schema.entrySet()){if(!r.containsKey(f.getKey()))throw new IllegalArgumentException("Original row "+i+" missing "+f.getKey());try{n.put(f.getKey(),normalized(r.get(f.getKey()),f.getValue(),textual));}catch(Exception e){throw new IllegalArgumentException("Original row "+i+" field "+f.getKey()+": "+e.getMessage());}}result.add(n);}return result;
    }
    static Integer compare(Object a,Object b){
        if(a==null||b==null)return a==b?0:null;
        if(a instanceof Long&&b instanceof Long)return Long.compare((Long)a,(Long)b);
        if(a instanceof Number&&b instanceof Number){double x=((Number)a).doubleValue(),y=((Number)b).doubleValue();return x==y?0:Double.compare(x,y);}
        if(a instanceof Boolean&&b instanceof Boolean)return Boolean.compare((Boolean)a,(Boolean)b);
        if(a instanceof String&&b instanceof String){String x=(String)a,y=(String)b;int i=0,j=0;while(i<x.length()&&j<y.length()){int p=x.codePointAt(i),q=y.codePointAt(j);if(p!=q)return Integer.compare(p,q);i+=Character.charCount(p);j+=Character.charCount(q);}return Integer.compare(x.length()-i,y.length()-j);}
        return null;
    }
    static boolean test(Object a,String op,Object b){Integer d=compare(a,b);switch(op){case "eq":return d!=null&&d==0;case "ne":return d==null||d!=0;case "lt":return d!=null&&d<0;case "le":return d!=null&&d<=0;case "gt":return d!=null&&d>0;case "ge":return d!=null&&d>=0;default:throw new IllegalArgumentException("Original comparator unresolved");}}
    static Object arithmetic(Object a,String op,Object b,String type){
        if(!(a instanceof Number)||!(b instanceof Number))throw new IllegalArgumentException("Original numeric operand missing");
        if(type.equals("integer")){if(!(a instanceof Long)||!(b instanceof Long))throw new IllegalArgumentException("Original exact integer operands required");long x=(Long)a,y=(Long)b;switch(op){case "+":return Math.addExact(x,y);case "-":return Math.subtractExact(x,y);case "*":return Math.multiplyExact(x,y);default:throw new IllegalArgumentException("Original integer arithmetic unresolved");}}
        double x=((Number)a).doubleValue(),y=((Number)b).doubleValue(),r;switch(op){case "+":r=x+y;break;case "-":r=x-y;break;case "*":r=x*y;break;case "/":if(y==0)throw new ArithmeticException("Original division by zero");r=x/y;break;default:throw new IllegalArgumentException("Original arithmetic unresolved");}if(!Double.isFinite(r))throw new ArithmeticException("Original finite output extent exceeded");return r;
    }
    static List<Object> key(Map<String,Object> row,String[] fields){List<Object> out=new ArrayList<>();for(String f:fields)out.add(row.get(f));return out;}
    static int order(Map<String,Object> a,Map<String,Object> b,String[] fields){for(String f:fields){Integer d=compare(a.get(f),b.get(f));if(d==null)throw new IllegalArgumentException("Original sort key comparison unresolved");if(d!=0)return d;}return 0;}
    static List<Map<String,Object>> preview(List<Map<String,Object>> r){return new ArrayList<>(r.subList(0,Math.min(r.size(),32)));}
    static final class StageResult {
        final int index,inputRows,outputRows;final List<Map<String,Object>> before,after;final List<String> checks;final boolean qualified;
        StageResult(int i,List<Map<String,Object>> a,List<Map<String,Object>> b,List<String> c,boolean q){index=i;inputRows=a.size();outputRows=b.size();before=preview(a);after=preview(b);checks=c;qualified=q;}
    }
    static final class Result {
        final List<StageResult> stages=new ArrayList<>();List<Map<String,Object>> output;String error;int failedStage=-1;boolean ok;
    }
    static boolean sameRows(List<Map<String,Object>> a,List<Map<String,Object>> b){return a.equals(b);}
    static Map<Map<String,Object>,Integer> multiplicity(List<Map<String,Object>> rows){Map<Map<String,Object>,Integer> out=new HashMap<>();for(Map<String,Object> r:rows)out.put(r,out.getOrDefault(r,0)+1);return out;}
    static String visible(Object v){if(v==null)return "Null";if(v instanceof Map||v instanceof List)try{StringWriter s=new StringWriter();JsonWriter w=new JsonWriter(s);writeValue(w,v);w.close();return s.toString();}catch(IOException e){return String.valueOf(v);}return String.valueOf(v);}
    @SuppressWarnings("unchecked") static void writeValue(JsonWriter w,Object x)throws IOException{
        if(x==null){w.nullValue();return;}if(x instanceof Boolean){w.value((Boolean)x);return;}if(x instanceof Number){w.value((Number)x);return;}if(x instanceof String){w.value((String)x);return;}
        if(x instanceof Map){w.beginObject();for(Map.Entry<String,Object> e:((Map<String,Object>)x).entrySet()){w.name(e.getKey());writeValue(w,e.getValue());}w.endObject();return;}
        if(x instanceof List){w.beginArray();for(Object v:(List<?>)x)writeValue(w,v);w.endArray();return;}throw new IOException("Original output value type unresolved");
    }
    static void write(OutputStream stream,List<Map<String,Object>> rows,String format,Map<String,String> schema)throws IOException{
        Writer out=new OutputStreamWriter(stream,StandardCharsets.UTF_8);if(format.equals("json")){JsonWriter w=new JsonWriter(out);w.setIndent("  ");writeValue(w,rows);w.flush();return;}
        char delimiter=format.equals("csv")?',':'\t';LinkedHashSet<String> fields=new LinkedHashSet<>(schema.keySet());for(Map<String,Object> r:rows)fields.addAll(r.keySet());writeLine(out,new ArrayList<>(fields),delimiter);
        for(Map<String,Object> r:rows){if(Thread.currentThread().isInterrupted())throw new InterruptedIOException("Local output interrupted");List<String> cells=new ArrayList<>();for(String f:fields){Object v=r.get(f);cells.add(v==null?"":visible(v));}writeLine(out,cells,delimiter);}out.flush();
    }
    static void writeLine(Writer out,List<String> fields,char delim)throws IOException{for(int i=0;i<fields.size();i++){if(i>0)out.write(delim);String v=fields.get(i);if(v.indexOf(delim)>=0||v.contains("\"")||v.contains("\r")||v.contains("\n"))out.write("\""+v.replace("\"","\"\"")+"\"");else out.write(v);}out.write("\r\n");}
}
