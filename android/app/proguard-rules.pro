# R8 optimized release. Android components are registered by the manifest;
# no broad keep-all rule or debug-only behavior is needed.
-keepattributes *Annotation*,Signature,InnerClasses,EnclosingMethod
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}

# JNI symbol names are bound to this exact class and native method names.
# R8 must not rename these entry points in owner-signed release APKs.
-keep class com.asterion.control.OnDeviceLlm { *; }
-keep class com.asterion.control.NativeControlKernel { *; }

# Default native-method rules preserve reachable names, not the constructor
# looked up only by character.rs. Retain its exact wire ABI.
-keep class com.asterion.control.ElysiumCharacter$Frame {
    <init>(java.lang.String,java.lang.String,java.lang.String,java.lang.String,java.lang.String,int,int,int,int,int[],double[],int,int,double,int,java.lang.String);
}

# The embedded WP09 SDK is a binary JNI/host callback contract. Native code
# resolves these exact class and callback names, including non-native methods.
-keep class org.asterion.runtime.** { *; }

# JNI invokes these callbacks by exact name; preserve them in owner release.
-keep class com.asterion.control.OnDeviceLlm$NativeStream { public void onStart(boolean,int,int,int); public void onToken(byte[]); public void onFinish(boolean,int); public void onPrefill(long); }

# Preserve JNI binary names with R8 9.1.
-dontrepackage
-keep class org.torproject.jni.TorService { *; }
