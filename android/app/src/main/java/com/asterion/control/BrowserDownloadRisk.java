package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.Locale;
import java.util.Set;

/** Local file-type observations, not a malware verdict. Never sends a file or
 * URL to a scanner. Unrecognized or passive-looking content is not proven safe. */
final class BrowserDownloadRisk {
    private static final Set<String> ACTIVE_EXT=Set.of("apk","apks","xapk","exe","msi","msp","com","scr","dll",
        "dex","so","elf","appimage","dmg","pkg","bat","cmd","ps1","vbs","vbe","js","jse","hta","sh",
        "jar","class","py","rb","pl","docm","xlsm","pptm","xlam","dotm","html","htm","svg","lnk","reg");
    private static final Set<String> ACTIVE_MIME=Set.of("application/vnd.android.package-archive","application/x-msdownload",
        "application/x-msdos-program","application/x-executable","application/x-sharedlib","application/x-elf",
        "application/x-dosexec","application/x-mach-binary","application/x-ms-installer","application/java-archive",
        "application/x-sh","application/x-bat","application/x-powershell","application/javascript","text/javascript",
        "text/html","application/xhtml+xml","image/svg+xml");
    private BrowserDownloadRisk(){}
    static String offered(String filename,String mime){
        String name=filename==null?"":filename.toLowerCase(Locale.ROOT).strip();
        int last=name.lastIndexOf('.');
        String ext=last<0?"":name.substring(last+1);
        String type=normalize(mime);
        if(ACTIVE_EXT.contains(ext)||ACTIVE_MIME.contains(type)||type.contains("macroenabled"))
            return "This file’s advertised type can install software, execute code, or contain active content. Save only if you trust its source.";
        return "";
    }
    private static String normalize(String mime){
        return mime==null?"":mime.split(";",2)[0].strip().toLowerCase(Locale.ROOT);
    }
    enum Kind { PE, DOS, ELF, MACH, DEX, CLASS, SCRIPT, HTML, SVG, ZIP, PDF, PNG, JPEG, GIF, OTHER }
    static Kind kind(byte[] bytes){
        if(starts(bytes,0x4d,0x5a)){
            if(bytes.length>=64){
                long pe=(bytes[60]&255L)|((bytes[61]&255L)<<8)|((bytes[62]&255L)<<16)|((bytes[63]&255L)<<24);
                if(pe>=0&&pe<=bytes.length-4&&startsAt(bytes,(int)pe,0x50,0x45,0,0))return Kind.PE;
            }
            return Kind.DOS;
        }
        if(starts(bytes,0x7f,0x45,0x4c,0x46))return Kind.ELF;
        if(starts(bytes,0xfe,0xed,0xfa,0xce)||starts(bytes,0xce,0xfa,0xed,0xfe)||
            starts(bytes,0xfe,0xed,0xfa,0xcf)||starts(bytes,0xcf,0xfa,0xed,0xfe))return Kind.MACH;
        if(starts(bytes,0x64,0x65,0x78,0x0a))return Kind.DEX;
        // CAFEBABE also identifies some universal Mach archives; both can contain executable code.
        if(starts(bytes,0xca,0xfe,0xba,0xbe))return Kind.CLASS;
        if(starts(bytes,0x23,0x21))return Kind.SCRIPT;
        if(starts(bytes,0x50,0x4b,0x03,0x04)||starts(bytes,0x50,0x4b,0x05,0x06)||starts(bytes,0x50,0x4b,0x07,0x08))return Kind.ZIP;
        if(starts(bytes,0x25,0x50,0x44,0x46,0x2d))return Kind.PDF;
        if(starts(bytes,0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a))return Kind.PNG;
        if(starts(bytes,0xff,0xd8,0xff))return Kind.JPEG;
        if(starts(bytes,0x47,0x49,0x46,0x38,0x37,0x61)||starts(bytes,0x47,0x49,0x46,0x38,0x39,0x61))return Kind.GIF;
        String text=new String(bytes,StandardCharsets.UTF_8).replaceFirst("^\\uFEFF","").stripLeading().toLowerCase(Locale.ROOT);
        if(text.startsWith("<!doctype html")||text.startsWith("<html")||text.startsWith("<script"))return Kind.HTML;
        if(text.startsWith("<svg")||text.startsWith("<?xml")&&text.matches("(?s).*<svg(?:\\s|>).*"))return Kind.SVG;
        return Kind.OTHER;
    }
    static boolean active(Kind kind){
        return switch(kind){case PE,DOS,ELF,MACH,DEX,CLASS,SCRIPT,HTML,SVG -> true;default -> false;};
    }
    static String observed(String filename,String mime,Kind kind){
        String type=normalize(mime);
        String metadata=offered(filename,type);
        if(active(kind)){
            String format=switch(kind){
                case PE -> "Windows PE executable";case DOS -> "DOS/Windows executable-like header";
                case ELF -> "ELF binary";case MACH -> "Mach-O binary";case DEX -> "Android DEX bytecode";
                case CLASS -> "Java class or universal Mach binary";case SCRIPT -> "script interpreter header";
                case HTML -> "active HTML content";case SVG -> "SVG content that may include active code";
                default -> "active content";
            };
            return "Local file header indicates "+format+". "+(metadata.isEmpty()?
                "This is not apparent from the advertised filename/type. ":"")+"Opening it can invoke another app or executable content. This is not a malware scan.";
        }
        if(!metadata.isEmpty())return metadata+" Local header checks do not establish whether the file is malicious.";
        boolean mismatch=(kind==Kind.ZIP&&(type.startsWith("image/")||type.equals("application/pdf")))||
            (kind==Kind.PDF&&type.startsWith("image/"))||
            ((kind==Kind.PNG||kind==Kind.JPEG||kind==Kind.GIF)&&type.equals("application/pdf"));
        if(mismatch)return "The local file header does not match the advertised document/image type. Review its source before opening. This is not a malware scan.";
        return "";
    }
    private static boolean starts(byte[] bytes,int... magic){return startsAt(bytes,0,magic);}
    private static boolean startsAt(byte[] bytes,int offset,int... magic){
        if(offset<0||offset>bytes.length-magic.length)return false;
        for(int i=0;i<magic.length;i++)if((bytes[offset+i]&255)!=magic[i])return false;
        return true;
    }
}
