package com.asterion.control;
import java.nio.file.*;
import java.util.*;
import java.util.zip.GZIPInputStream;
import java.io.*;
public final class BrowserProceduralCosmeticProof {
 static void check(boolean value,String label){if(!value)throw new AssertionError(label);}
 public static void main(String[] args)throws Exception{
  var assets=Path.of("android/app/src/browserData/assets/browser");
  var psl=BrowserSiteBoundary.readPinned(Files.newInputStream(assets.resolve("public_suffix_list.dat")));
  var custom=new BrowserProceduralCosmeticFilters.Builder(psl);
  for(String line:List.of("example.test#?#.ad:has-text(Sponsored)",
       "example.test#?#.card:has(> span:has-text(Ad))",
       "example.test,~safe.example.test#?#p:has-text(Paid)",
       "safe.example.test#@?#.ad:has-text(Sponsored)",
       "#?#.global:has-text(Ad)","example.test#?#body:has-text(Ad)",
       "example.test#?#div:has-text(Ad)","example.test#?#.ad:has-text(/Ad/i)",
       "example.test#?#.ad:has-text(Ad) + div","example.test#?#.ad, body:has-text(Ad)",
       "example.test#?#.ad:has-text(Ad):remove()","example.test#?#.ad:has-text(Sponsored)"))
       custom.accept(line);
  var book=custom.build();
  check(book.count()==3,"accepted count");
  check(book.forHost("example.test").size()==3,"exact site");
  check(book.forHost("safe.example.test").size()==1,"exception and exclusion");
  check(book.forHost("example.test.evil.org").isEmpty(),"not suffix substring");
  check(book.forHost("other.test").isEmpty(),"no generic");
  var pinned=new BrowserProceduralCosmeticFilters.Builder(psl);
  try(var stream=new GZIPInputStream(Files.newInputStream(assets.resolve("BrowserEasyList.gzip")));
      var reader=new BufferedReader(new InputStreamReader(stream,java.nio.charset.StandardCharsets.UTF_8))){
   for(String line;(line=reader.readLine())!=null;)pinned.accept(line);
  }
  var rules=pinned.build();
  check(rules.forHost("www.bestbuy.com").stream().anyMatch(x->x.target().equals(".plp-ninja-carousel")&&x.literal().equals("Sponsored")),"shipping direct");
  check(rules.forHost("www.booking.com").stream().anyMatch(x->x.descendant().equals("span")&&x.literal().equals("Promoted")),"shipping nested");
  System.out.println("Pinned literal-text rules accepted: "+rules.count());
  Files.writeString(Path.of(args[0]),BrowserProceduralCosmeticScript.install("[[\".ad\",\"\",\"Sponsored\"],[\".card\",\"> span\",\"Ad\"]]","\"about:blank\"",1,"\"as-proc-fixture\""));
  Files.writeString(Path.of(args[0]+".append"),BrowserProceduralCosmeticScript.append("[[\".extra\",\"\",\"Promoted\"]]","\"about:blank\"",1));
 }
}
