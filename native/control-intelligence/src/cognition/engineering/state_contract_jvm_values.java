import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;

/** Closed JSON value ABI for generated source contracts. No object
 * deserialization, reflected class construction or domain assumptions. */
final class StateContractValues {
    private static final BigInteger MIN=BigInteger.valueOf(Long.MIN_VALUE), MAX=BigInteger.ONE.shiftLeft(64).subtract(BigInteger.ONE);
    static Map<String,Object> map(Object... args){Map<String,Object> m=new LinkedHashMap<>();for(int i=0;i<args.length;i+=2)m.put((String)args[i],args[i+1]);return m;}
    @SuppressWarnings("unchecked") static Map<String,Object> record(Object v){if(!(v instanceof Map<?,?> m)||m.keySet().stream().anyMatch(k->!(k instanceof String)))throw new IllegalArgumentException("Expected original record");return (Map<String,Object>)m;}
    @SuppressWarnings("unchecked") static List<Object> array(Object v){if(!(v instanceof List<?>))throw new IllegalArgumentException("Expected original collection");return (List<Object>)v;}
    static BigInteger integer(Object x){return x instanceof BigInteger n?n:x instanceof Long||x instanceof Integer?BigInteger.valueOf(((Number)x).longValue()):null;}
    static long revision(Object v){return Objects.requireNonNull(integer(record(v).get("revision"))).longValueExact();}
    static String pin(Object x)throws Exception{return hash(encode(x));}
    static String hash(String x)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(x.getBytes(StandardCharsets.UTF_8)));}
    static boolean same(Object a,Object b){return encode(a).equals(encode(b));}
    static Object parse(String text){Reader r=new Reader(text);Object v=r.value();r.ws();if(r.i!=text.length())throw r.bad();return v;}
    private static final class Reader {
        final String text;int i,depth;
        Reader(String text){this.text=Objects.requireNonNull(text);}
        IllegalArgumentException bad(){return new IllegalArgumentException("Invalid original JSON at character "+i);}
        void ws(){while(i<text.length()&&" \t\r\n".indexOf(text.charAt(i))>=0)i++;}
        boolean ch(char c){ws();if(i<text.length()&&text.charAt(i)==c){i++;return true;}return false;}
        void need(char c){if(!ch(c))throw bad();}
        Object value(){ws();if(i>=text.length())throw bad();if(++depth>512)throw new IllegalArgumentException("Original JSON nesting exceeds parser stack admission");try{
            char c=text.charAt(i);if(c=='"')return string();
            if(c=='{'){i++;Map<String,Object> m=new LinkedHashMap<>();if(ch('}'))return m;do{ws();String key=string();need(':');if(m.containsKey(key))throw bad();m.put(key,value());}while(ch(','));need('}');return m;}
            if(c=='['){i++;List<Object> a=new ArrayList<>();if(ch(']'))return a;do{a.add(value());}while(ch(','));need(']');return a;}
            if(text.startsWith("true",i)){i+=4;return true;}if(text.startsWith("false",i)){i+=5;return false;}if(text.startsWith("null",i)){i+=4;return null;}
            int start=i;if(c=='-')i++;if(i>=text.length())throw bad();if(text.charAt(i)=='0')i++;else{if(text.charAt(i)<'1'||text.charAt(i)>'9')throw bad();while(i<text.length()&&digit(text.charAt(i)))i++;}
            boolean decimal=false;if(i<text.length()&&text.charAt(i)=='.'){decimal=true;i++;int a=i;while(i<text.length()&&digit(text.charAt(i)))i++;if(a==i)throw bad();}
            if(i<text.length()&&(text.charAt(i)=='e'||text.charAt(i)=='E')){decimal=true;i++;if(i<text.length()&&(text.charAt(i)=='+'||text.charAt(i)=='-'))i++;int a=i;while(i<text.length()&&digit(text.charAt(i)))i++;if(a==i)throw bad();}
            String raw=text.substring(start,i);if(decimal){double value=Double.parseDouble(raw);if(!Double.isFinite(value))throw bad();return value;}
            BigInteger n=new BigInteger(raw);if(n.compareTo(MIN)<0||n.compareTo(MAX)>0)throw bad();return n.bitLength()<64?n.longValue():n;
        }finally{depth--;}}
        boolean digit(char c){return c>='0'&&c<='9';}
        String string(){if(i>=text.length()||text.charAt(i++)!='"')throw bad();StringBuilder b=new StringBuilder();while(i<text.length()){char c=text.charAt(i++);if(c=='"'){String s=b.toString();for(int j=0;j<s.length();j++){char x=s.charAt(j);if(Character.isHighSurrogate(x)){if(++j>=s.length()||!Character.isLowSurrogate(s.charAt(j)))throw bad();}else if(Character.isLowSurrogate(x))throw bad();}return s;}if(c<0x20)throw bad();if(c!='\\'){b.append(c);continue;}if(i>=text.length())throw bad();char e=text.charAt(i++);switch(e){case '"','\\','/'->b.append(e);case 'b'->b.append('\b');case 'f'->b.append('\f');case 'n'->b.append('\n');case 'r'->b.append('\r');case 't'->b.append('\t');case 'u'->{if(i+4>text.length())throw bad();for(int j=i;j<i+4;j++)if("0123456789abcdefABCDEF".indexOf(text.charAt(j))<0)throw bad();try{b.append((char)Integer.parseInt(text.substring(i,i+4),16));}catch(NumberFormatException ex){throw bad();}i+=4;}default->throw bad();}}throw bad();}
    }
    static String quote(String s){StringBuilder b=new StringBuilder("\"");for(int i=0;i<s.length();i++){char c=s.charAt(i);switch(c){case '"'->b.append("\\\"");case '\\'->b.append("\\\\");case '\b'->b.append("\\b");case '\f'->b.append("\\f");case '\n'->b.append("\\n");case '\r'->b.append("\\r");case '\t'->b.append("\\t");default->{if(c<0x20)b.append(String.format(Locale.ROOT,"\\u%04x",(int)c));else if(Character.isHighSurrogate(c)){if(i+1>=s.length()||!Character.isLowSurrogate(s.charAt(i+1)))throw new IllegalArgumentException("Invalid UTF-16");b.append(c).append(s.charAt(++i));}else if(Character.isLowSurrogate(c))throw new IllegalArgumentException("Invalid UTF-16");else b.append(c);}}}return b.append('"').toString();}
    static String encode(Object x){if(x==null)return "null";if(x instanceof Boolean)return x.toString();BigInteger n=integer(x);if(n!=null){if(n.compareTo(MIN)<0||n.compareTo(MAX)>0)throw new IllegalArgumentException("Original integer out of range");return n.toString();}if(x instanceof Number d){double v=d.doubleValue();if(!Double.isFinite(v))throw new IllegalArgumentException("Original finite number required");return Double.toString(v);}if(x instanceof String s)return quote(s);StringJoiner out;if(x instanceof List<?> a){out=new StringJoiner(",","[","]");for(Object v:a)out.add(encode(v));return out.toString();}Map<String,Object> m=record(x);out=new StringJoiner(",","{","}");for(String key:new TreeSet<>(m.keySet()))out.add(quote(key)+":"+encode(m.get(key)));return out.toString();}
    static boolean matches(Object declared,Object x){
        Map<String,Object> s=record(declared);String kind=(String)s.get("kind");
        return switch(kind){
            case "any"->true;case "null"->x==null;case "boolean"->x instanceof Boolean;case "string"->x instanceof String;
            case "integer","unsignedInteger"->{BigInteger n=integer(x),lo=s.containsKey("minimum")?new BigInteger(s.get("minimum").toString()):kind.equals("unsignedInteger")?BigInteger.ZERO:MIN,hi=s.containsKey("maximum")?new BigInteger(s.get("maximum").toString()):kind.equals("unsignedInteger")?MAX:BigInteger.valueOf(Long.MAX_VALUE);yield n!=null&&n.compareTo(lo)>=0&&n.compareTo(hi)<=0;}
            case "number"->x instanceof Number n&&Double.isFinite(n.doubleValue());
            case "array"->{if(!(x instanceof List<?> a)||s.containsKey("length")&&a.size()!=((Number)s.get("length")).longValue())yield false;boolean ok=true;for(Object v:a)if(!matches(s.get("items"),v)){ok=false;break;}yield ok;}
            case "record"->{if(!(x instanceof Map<?,?> m))yield false;Map<String,Object> f=record(s.get("fields"));List<?> optional=s.get("optionalFields") instanceof List<?> a?a:List.of();boolean ok=true;for(String key:f.keySet()){if(!m.containsKey(key)?!optional.contains(key):!matches(f.get(key),m.get(key))){ok=false;break;}}if(ok&&Boolean.FALSE.equals(s.get("additional")))for(Object key:m.keySet())if(!f.containsKey(key)){ok=false;break;}yield ok;}
            case "union"->{boolean ok=false;for(Object shape:array(s.get("options")))if(matches(shape,x)){ok=true;break;}yield ok;}
            default->false;
        };
    }
}
