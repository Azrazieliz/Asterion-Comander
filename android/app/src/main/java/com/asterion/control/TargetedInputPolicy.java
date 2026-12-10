package com.asterion.control;

/** Exact semantic target matching. The service supplies observed identity,
 * focused application window and native accessibility node properties. */
final class TargetedInputPolicy {
    private TargetedInputPolicy(){}
    static boolean valid(String pkg,String signer,long version,long updated,String id,String text){
        return pkg!=null&&pkg.length()<=180&&pkg.matches("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*){1,12}")&&
            signer!=null&&signer.matches("[a-f0-9]{64}(\\+[a-f0-9]{64}){0,7}")&&
            String.join("+",new java.util.TreeSet<>(java.util.Arrays.asList(signer.split("\\+")))).equals(signer)&&
            version>0&&version<=9007199254740991L&&updated>0&&updated<=9007199254740991L&&
            id!=null&&id.matches(java.util.regex.Pattern.quote(pkg)+":id/[A-Za-z0-9_]{1,120}")&&
            text!=null&&!text.isBlank()&&text.length()<=300;
    }
    static boolean identity(String pkg,String signer,long version,long updated,
                            String actualPkg,String actualSigner,long actualVersion,long actualUpdated){
        return pkg.equals(actualPkg)&&signer.equals(actualSigner)&&version==actualVersion&&updated==actualUpdated;
    }
    static boolean node(String pkg,int window,String id,String text,String actualPkg,int actualWindow,String actualId,
                        String actualText,String actualDescription,boolean visible,boolean enabled,boolean clickable,boolean click){
        return pkg.equals(actualPkg)&&window==actualWindow&&id.equals(actualId)&&
            (text.equals(actualText)||text.equals(actualDescription))&&visible&&enabled&&(!click||clickable);
    }
}
