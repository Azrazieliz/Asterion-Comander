package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;

/** Actual worker cursor metadata inside the same original JPEG. No synthesized
 * cursor observation and no changes to the existing binary frame envelope. */
final class DesktopCursorFrame {
  private static final byte[] MAGIC="ASTCUR1".getBytes(StandardCharsets.US_ASCII);
  private static final int PAYLOAD=MAGIC.length+9,MARKER_BYTES=PAYLOAD+4;
  record Position(int x,int y){}
  static Position parse(byte[] packet,int offset,int width,int height){
    if(packet==null||offset<0||packet.length-offset<MARKER_BYTES+4||width<1||height<1||
      (packet[offset]&255)!=0xff||(packet[offset+1]&255)!=0xd8||
      (packet[packet.length-2]&255)!=0xff||(packet[packet.length-1]&255)!=0xd9)
      throw new IllegalArgumentException("Invalid original JPEG");
    int at=offset+2;
    if((packet[at]&255)==0xff&&(packet[at+1]&255)==0xe0){
      int extent=((packet[at+2]&255)<<8)|(packet[at+3]&255);
      if(extent<2||at+2+extent>packet.length-2)throw new IllegalArgumentException("Invalid JFIF marker");
      at+=2+extent;
    }
    if(packet.length-at<MARKER_BYTES+2||(packet[at]&255)!=0xff||(packet[at+1]&255)!=0xef||
      (((packet[at+2]&255)<<8)|(packet[at+3]&255))!=PAYLOAD+2)
      throw new IllegalArgumentException("Invalid bound cursor marker");
    for(int i=0;i<MAGIC.length;i++)if(packet[at+4+i]!=MAGIC[i])throw new IllegalArgumentException("Invalid bound cursor identity");
    ByteBuffer data=ByteBuffer.wrap(packet,at+4+MAGIC.length,9);
    int known=data.get()&255,x=data.getInt(),y=data.getInt();
    if(known==0&&x==0&&y==0)return null;
    if(known==1&&x>=0&&x<width&&y>=0&&y<height)return new Position(x,y);
    throw new IllegalArgumentException("Invalid observed pointer coordinate");
  }
  static Position target(Position origin,double dx,double dy,double scale,int width,int height){
    if(origin==null||width<1||height<1||origin.x()<0||origin.x()>=width||origin.y()<0||origin.y()>=height||
      !Double.isFinite(dx)||!Double.isFinite(dy)||!Double.isFinite(scale)||scale<=0)return null;
    double x=origin.x()+dx/scale,y=origin.y()+dy/scale;
    return new Position((int)Math.round(Math.max(0,Math.min(width-1,x))),
                        (int)Math.round(Math.max(0,Math.min(height-1,y))));
  }
}
