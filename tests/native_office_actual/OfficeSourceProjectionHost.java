package com.asterion.control;
import org.json.*;import java.io.*;import java.nio.file.*;
public final class OfficeSourceProjectionHost{
 static JSONObject kernel(JSONObject q)throws Exception{
  Process p=new ProcessBuilder(System.getProperty("control.kernel")).start();
  try(var writer=new BufferedWriter(new OutputStreamWriter(p.getOutputStream()));var reader=new BufferedReader(new InputStreamReader(p.getInputStream()))){writer.write(q.toString());writer.newLine();writer.flush();JSONObject reply=new JSONObject(reader.readLine());if(!reply.getBoolean("ok"))throw new IllegalStateException(reply.optString("error"));return reply.getJSONObject("result");}finally{p.destroy();}
 }
 public static void main(String[] args)throws Exception{
  Path workbook=Path.of(args[0]),deck=Path.of(args[1]);byte[] x=Files.readAllBytes(workbook),p=Files.readAllBytes(deck);
  var sheet=ControlOfficeSourceProjection.observe("owner-reviewed-xlsx",ControlOfficeSourceProjection.XLSX,x,OfficeSourceProjectionHost::kernel,()->false);
  if(!sheet.text().contains("Cell B2 has number value 42.")||!sheet.text().contains("Original formula text: \"B2*2\"; cached value only, not evaluated.")||!sheet.originalSha256().equals(NexusLibraryProtocol.hash(x))||!sheet.textSha256().equals(NexusLibraryProtocol.hash(sheet.text().getBytes(java.nio.charset.StandardCharsets.UTF_8))))throw new AssertionError(sheet.text());
  var slide=ControlOfficeSourceProjection.observe("owner-reviewed-pptx",ControlOfficeSourceProjection.PPTX,p,OfficeSourceProjectionHost::kernel,()->false);
  if(!slide.text().contains("Original briefing & status")||!slide.originalSha256().equals(NexusLibraryProtocol.hash(p)))throw new AssertionError(slide.text());
  try{ControlOfficeSourceProjection.observe("owner-reviewed-xlsx",ControlOfficeSourceProjection.XLSX,x,(q)->{throw new AssertionError("cancelled source admitted");},()->true);throw new AssertionError("cancellation accepted");}catch(InterruptedException expected){}
  System.out.println("actual Control Office shared Java source projection invokes native original observer, preserves package and projection SHA, worksheet formula nonexecution and original slide text; cancelled source refused");
 }
}
