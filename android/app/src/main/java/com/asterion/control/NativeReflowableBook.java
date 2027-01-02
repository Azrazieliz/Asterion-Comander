package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.zip.CRC32;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/** EPUB 3 reflowable format conversion of actual native-authored blocks.
 * No generated prose or layout inference; the exact text and heading
 * hierarchy are carried into standard editable XHTML package members. */
final class NativeReflowableBook {
    static final String MIME="application/epub+zip",FILENAME="source-document.epub";
    record Block(String kind,int level,String text){}
    record Spec(List<Block> blocks,String language,String sourceSha,String planSha,List<String> sourcePins,String modified){}
    private record Chapter(String path,int first,List<Block> blocks){}
    private static final String XML="<?xml version=\"1.0\" encoding=\"UTF-8\"?>";
    private NativeReflowableBook(){}
    private static String escaped(String source){
        StringBuilder out=new StringBuilder();for(int i=0;i<source.length();){int cp=source.codePointAt(i);i+=Character.charCount(cp);
            if(!(cp==9||cp==10||cp==13||cp>=32&&cp<=0xd7ff||cp>=0xe000&&cp<=0xfffd||cp>=0x10000&&cp<=0x10ffff))throw new IllegalArgumentException("Unrepresentable XML source character");
            switch(cp){case '&'->out.append("&amp;");case '<'->out.append("&lt;");case '>'->out.append("&gt;");case '"'->out.append("&quot;");case '\''->out.append("&apos;");case '\r'->out.append("&#13;");default->out.appendCodePoint(cp);}
        }return out.toString();
    }
    private static boolean pin(String x){return x!=null&&x.matches("[0-9a-f]{64}");}
    private static String title(Spec spec){for(Block b:spec.blocks())if(b.kind().equals("title")&&!b.text().isBlank())return b.text();for(Block b:spec.blocks())if(b.kind().equals("heading")&&!b.text().isBlank())return b.text();return "Source-authored document";}
    private static void validate(Spec spec,long budget){
        if(spec.blocks().isEmpty()||!spec.language().matches("[a-z]{2,3}(?:-[A-Za-z0-9]{2,8})*")||!pin(spec.sourceSha())||!pin(spec.planSha())||spec.sourcePins().isEmpty()||spec.sourcePins().stream().anyMatch(x->!pin(x))||
            !Instant.parse(spec.modified()).toString().equals(spec.modified())||budget<4096)throw new IllegalArgumentException("Invalid reviewed native book source");
        long source=0;for(Block block:spec.blocks()){
            if(!java.util.Set.of("title","heading","paragraph","quote","subtitle","caption","code").contains(block.kind())||block.level()<1||block.level()>6||block.text()==null)throw new IllegalArgumentException("Unsupported native document block");
            source=Math.addExact(source,Math.addExact(block.text().length()*6L,512));if(source>budget)throw new IllegalArgumentException("Reflowable book exceeds current materialization grant");
        }
        if((long)spec.sourcePins().size()*256>budget-source)throw new IllegalArgumentException("Book provenance extent exceeds current grant");
    }
    private static List<Chapter> chapters(Spec spec){
        int top=spec.blocks().stream().filter(b->b.kind().equals("heading")).mapToInt(Block::level).min().orElse(1);
        List<Chapter> out=new ArrayList<>();int first=0;boolean heading=false;for(int i=0;i<spec.blocks().size();i++){Block block=spec.blocks().get(i);
            if(block.kind().equals("heading")&&block.level()==top&&heading&&i>first){out.add(new Chapter("chapter-"+(out.size()+1)+".xhtml",first,List.copyOf(spec.blocks().subList(first,i))));first=i;heading=false;}
            if(block.kind().equals("heading"))heading=true;
        }
        if(first<spec.blocks().size())out.add(new Chapter("chapter-"+(out.size()+1)+".xhtml",first,List.copyOf(spec.blocks().subList(first,spec.blocks().size()))));return out;
    }
    private static String xhtml(String language,String name,String body){return XML+"<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\""+escaped(language)+"\" lang=\""+escaped(language)+"\"><head><title>"+escaped(name)+"</title><link rel=\"stylesheet\" href=\"book.css\"/></head><body>"+body+"</body></html>";}
    private static String tag(Block block){return switch(block.kind()){case "title"->"h1";case "heading"->"h"+Math.min(6,block.level()+1);case "quote"->"blockquote";case "code"->"pre";default->"p";};}
    private static final class Nav{final int level;final String href,text;final List<Nav> children=new ArrayList<>();Nav(int level,String href,String text){this.level=level;this.href=href;this.text=text;}}
    private static void nav(List<Nav> nodes,StringBuilder out){out.append("<ol>");for(Nav item:nodes){out.append("<li><a href=\"").append(escaped(item.href)).append("\">").append(escaped(item.text)).append("</a>");if(!item.children.isEmpty())nav(item.children,out);out.append("</li>");}out.append("</ol>");}
    static Map<String,byte[]> parts(Spec spec,long budget){
        validate(spec,budget);String name=title(spec),lang=spec.language();List<Chapter> chapters=chapters(spec);
        LinkedHashMap<String,byte[]> parts=new LinkedHashMap<>();put(parts,"mimetype",MIME);put(parts,"META-INF/container.xml",XML+"<container xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\" version=\"1.0\"><rootfiles><rootfile full-path=\"EPUB/package.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>");
        StringBuilder manifest=new StringBuilder("<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/><item id=\"css\" href=\"book.css\" media-type=\"text/css\"/>");
        StringBuilder spine=new StringBuilder(),metadata=new StringBuilder("<dc:identifier id=\"book-id\">urn:sha256:").append(spec.sourceSha()).append("</dc:identifier><dc:title>").append(escaped(name)).append("</dc:title><dc:language>").append(escaped(lang)).append("</dc:language><meta property=\"dcterms:modified\">").append(spec.modified()).append("</meta><dc:source>urn:sha256:").append(spec.planSha()).append("</dc:source>");
        for(String pin:spec.sourcePins())metadata.append("<dc:source>urn:sha256:").append(pin).append("</dc:source>");
        List<Nav> roots=new ArrayList<>(),stack=new ArrayList<>();
        for(int ci=0;ci<chapters.size();ci++){
            Chapter chapter=chapters.get(ci);int n=ci+1;manifest.append("<item id=\"c").append(n).append("\" href=\"").append(chapter.path()).append("\" media-type=\"application/xhtml+xml\"/>");spine.append("<itemref idref=\"c").append(n).append("\"/>");
            StringBuilder body=new StringBuilder();String chapterTitle=name;
            for(int j=0;j<chapter.blocks().size();j++){
                Block b=chapter.blocks().get(j);int index=chapter.first()+j;String id="b"+index,t=tag(b);String css=b.kind().equals("subtitle")||b.kind().equals("caption")?" class=\""+b.kind()+"\"":"";
                body.append('<').append(t).append(" id=\"").append(id).append('"').append(css).append('>');if(b.kind().equals("code"))body.append("<code>");body.append(escaped(b.text()));if(b.kind().equals("code"))body.append("</code>");body.append("</").append(t).append('>');
                if(b.kind().equals("heading")||b.kind().equals("title")){
                    if(b.kind().equals("heading")&&chapterTitle.equals(name))chapterTitle=b.text();
                    int level=b.kind().equals("title")?0:b.level();Nav item=new Nav(level,chapter.path()+"#"+id,b.text().isBlank()?name:b.text());
                    while(!stack.isEmpty()&&stack.get(stack.size()-1).level>=item.level)stack.remove(stack.size()-1);
                    (stack.isEmpty()?roots:stack.get(stack.size()-1).children).add(item);stack.add(item);
                }
            }
            put(parts,"EPUB/"+chapter.path(),xhtml(lang,chapterTitle,body.toString()));
        }
        if(roots.isEmpty())roots.add(new Nav(0,chapters.get(0).path()+"#b0",name));
        String contents=switch(lang){case "fr"->"Sommaire";case "de"->"Inhaltsverzeichnis";case "ja"->"目次";default->"Contents";};StringBuilder toc=new StringBuilder("<nav epub:type=\"toc\" id=\"toc\"><h1>").append(contents).append("</h1>");nav(roots,toc);toc.append("</nav>");
        put(parts,"EPUB/nav.xhtml",xhtml(lang,contents,toc.toString()));
        put(parts,"EPUB/book.css","body{font-family:serif;line-height:1.55;margin:5%;}p,blockquote,h1,h2,h3,h4,h5,h6,pre{white-space:pre-wrap;overflow-wrap:anywhere;}h1,h2,h3,h4,h5,h6{break-after:avoid;}blockquote{margin-inline:1.5em;}pre,code{font-family:monospace;} .subtitle,.caption{font-style:italic;}");
        put(parts,"EPUB/package.opf",XML+"<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"book-id\" xml:lang=\""+escaped(lang)+"\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">"+metadata+"</metadata><manifest>"+manifest+"</manifest><spine>"+spine+"</spine></package>");
        long actual=0;for(var item:parts.entrySet()){actual=Math.addExact(actual,item.getValue().length+item.getKey().length()*2L+128);if(actual>budget)throw new IllegalArgumentException("Exact EPUB package exceeds current grant");}
        return parts;
    }
    private static void put(Map<String,byte[]> parts,String path,String body){if(parts.put(path,body.getBytes(StandardCharsets.UTF_8))!=null)throw new IllegalArgumentException("Duplicate EPUB member");}
    // OCF requires mimetype at offset zero, STORED and with no extra field.
    // Write the small standard ZIP container explicitly; no implementation
    // dependent timestamp/extrafield behavior or executable archive content.
    private static void u16(ByteArrayOutputStream out,long n){out.write((int)n&255);out.write((int)(n>>>8)&255);}
    private static void u32(ByteArrayOutputStream out,long n){u16(out,n);u16(out,n>>>16);}
    static byte[] encode(Spec spec,long budget)throws Exception{
        Map<String,byte[]> entries=parts(spec,budget);if(entries.size()>65535)throw new IllegalArgumentException("ZIP directory extent");
        ByteArrayOutputStream out=new ByteArrayOutputStream(),central=new ByteArrayOutputStream();
        for(var item:entries.entrySet()){
            byte[] path=item.getKey().getBytes(StandardCharsets.UTF_8),data=item.getValue();CRC32 crc=new CRC32();crc.update(data);long off=out.size(),sum=crc.getValue();
            u32(out,0x04034b50);u16(out,20);u16(out,0x800);u16(out,0);u16(out,0);u16(out,33);u32(out,sum);u32(out,data.length);u32(out,data.length);u16(out,path.length);u16(out,0);out.write(path);out.write(data);
            u32(central,0x02014b50);u16(central,20);u16(central,20);u16(central,0x800);u16(central,0);u16(central,0);u16(central,33);u32(central,sum);u32(central,data.length);u32(central,data.length);u16(central,path.length);u16(central,0);u16(central,0);u16(central,0);u16(central,0);u32(central,0);u32(central,off);central.write(path);
        }
        long start=out.size(),size=central.size();central.writeTo(out);u32(out,0x06054b50);u16(out,0);u16(out,0);u16(out,entries.size());u16(out,entries.size());u32(out,size);u32(out,start);u16(out,0);
        if(out.size()>budget)throw new IllegalArgumentException("EPUB archive exceeds current grant");byte[] bytes=out.toByteArray();verify(spec,bytes,budget);return bytes;
    }
    private static long little(byte[] b,int at,int n){if(at<0||at>b.length-n)throw new SecurityException("EPUB ZIP offset");long value=0;for(int i=0;i<n;i++)value|=(long)(b[at+i]&255)<<(8*i);return value;}
    private static boolean nameAt(byte[] bytes,int start,byte[] name){if(start<0||start>bytes.length-name.length)return false;for(int i=0;i<name.length;i++)if(bytes[start+i]!=name[i])return false;return true;}
    private static void directory(Map<String,byte[]> expected,byte[] bytes){
        int end=bytes.length-22;if(little(bytes,end,4)!=0x06054b50L||little(bytes,end+4,4)!=0||little(bytes,end+8,2)!=expected.size()||little(bytes,end+10,2)!=expected.size()||little(bytes,end+20,2)!=0)throw new SecurityException("EPUB central directory extent");
        int ptr=Math.toIntExact(little(bytes,end+16,4));if(ptr<0||ptr>end||little(bytes,end+12,4)!=(long)end-ptr)throw new SecurityException("EPUB central directory bounds");
        int first=ptr,local=0;for(var item:expected.entrySet()){
            byte[] name=item.getKey().getBytes(StandardCharsets.UTF_8),data=item.getValue();CRC32 crc=new CRC32();crc.update(data);
            if(little(bytes,ptr,4)!=0x02014b50L||little(bytes,ptr+8,2)!=0x800||little(bytes,ptr+10,2)!=0||little(bytes,ptr+16,4)!=crc.getValue()||little(bytes,ptr+20,4)!=data.length||little(bytes,ptr+24,4)!=data.length||little(bytes,ptr+28,2)!=name.length||little(bytes,ptr+30,4)!=0||little(bytes,ptr+34,2)!=0||little(bytes,ptr+42,4)!=local||ptr+46+name.length>end||
                !nameAt(bytes,ptr+46,name))throw new SecurityException("EPUB central member changed");
            if(little(bytes,local,4)!=0x04034b50L||little(bytes,local+6,2)!=0x800||little(bytes,local+8,2)!=0||little(bytes,local+14,4)!=crc.getValue()||little(bytes,local+18,4)!=data.length||little(bytes,local+22,4)!=data.length||little(bytes,local+26,2)!=name.length||little(bytes,local+28,2)!=0||local+30+name.length>first||
                !nameAt(bytes,local+30,name))throw new SecurityException("EPUB local member changed");
            ptr=Math.addExact(ptr,46+name.length);local=Math.addExact(local,Math.addExact(30+name.length,data.length));
        }
        if(ptr!=end||local!=first)throw new SecurityException("Unaccounted EPUB archive bytes");
    }
    static void verify(Spec spec,byte[] bytes,long budget)throws Exception{
        if(bytes.length>budget||bytes.length<58||bytes[0]!=80||bytes[1]!=75||bytes[2]!=3||bytes[3]!=4||bytes[8]!=0||bytes[9]!=0||bytes[26]!=8||bytes[27]!=0||bytes[28]!=0||bytes[29]!=0)throw new SecurityException("EPUB first member layout changed");
        Map<String,byte[]> expected=parts(spec,budget);directory(expected,bytes);try(ZipInputStream in=new ZipInputStream(new ByteArrayInputStream(bytes),StandardCharsets.UTF_8)){
            for(var item:expected.entrySet()){ZipEntry entry=in.getNextEntry();byte[] exact=item.getValue();if(entry==null||!item.getKey().equals(entry.getName())||entry.isDirectory()||entry.getMethod()!=ZipEntry.STORED||entry.getSize()!=exact.length)throw new SecurityException("EPUB member identity changed");
                byte[] observed=in.readNBytes(exact.length);if(!Arrays.equals(observed,exact)||in.read()!=-1)throw new SecurityException("EPUB member content changed");in.closeEntry();}
            if(in.getNextEntry()!=null)throw new SecurityException("Unexpected EPUB member");
        }
    }
}
