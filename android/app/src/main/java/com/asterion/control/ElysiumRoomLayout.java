package com.asterion.control;

import java.io.*;
import java.util.*;

/** Owner-authored local virtual geometry only. No conversation, source asset,
 * Character identity, native result, permissions or inferred activity is saved. */
final class ElysiumRoomLayout {
    enum Station {
        WORK("Work"), LAB("Laboratory"), KNOWLEDGE("Knowledge");
        final String label; Station(String label){this.label=label;}
    }
    record Point(int x,int y){
        Point {if(x<0||x>1000||y<0||y>1000)throw new IllegalArgumentException("Invalid room position");}
        static Point fraction(float x,float y){return new Point(Math.round(Math.max(0,Math.min(1,x))*1000),Math.round(Math.max(0,Math.min(1,y))*1000));}
    }
    record Room(UUID id,String name,Point resident,Map<Station,Point> stations){
        Room {Objects.requireNonNull(id);name=title(name);Objects.requireNonNull(resident);stations=Map.copyOf(stations);}
        Room renamed(String next){return new Room(id,next,resident,stations);}
        Room move(Station station,Point point){
            if(station==null)return new Room(id,name,point,stations);
            if(!stations.containsKey(station))throw new IllegalArgumentException("Station removed");
            return stationed(station,point);
        }
        Room stationed(Station station,Point point){var next=new EnumMap<Station,Point>(Station.class);next.putAll(stations);next.put(station,point);return new Room(id,name,resident,next);}
        Room remove(Station station){var next=new EnumMap<Station,Point>(Station.class);next.putAll(stations);next.remove(station);return new Room(id,name,resident,next);}
    }
    final List<Room> rooms;final UUID active;
    ElysiumRoomLayout(List<Room> rooms,UUID active){
        this.rooms=List.copyOf(rooms);this.active=active;
        HashSet<UUID> identities=new HashSet<>();for(Room room:rooms)if(!identities.add(room.id()))throw new IllegalArgumentException("Repeated room");
        if(rooms.isEmpty()?active!=null:active==null||!identities.contains(active))throw new IllegalArgumentException("Invalid active room");
    }
    static ElysiumRoomLayout empty(){return new ElysiumRoomLayout(List.of(),null);}
    Room current(){for(Room room:rooms)if(room.id().equals(active))return room;return null;}
    ElysiumRoomLayout add(String name){
        Room room=new Room(UUID.randomUUID(),name,new Point(500,740),Map.of(Station.WORK,new Point(120,150),Station.LAB,new Point(500,150),Station.KNOWLEDGE,new Point(880,150)));
        var next=new ArrayList<>(rooms);next.add(room);return new ElysiumRoomLayout(next,room.id());
    }
    ElysiumRoomLayout select(UUID id){return new ElysiumRoomLayout(rooms,id);}
    ElysiumRoomLayout replace(Room room){var next=new ArrayList<>(rooms);for(int i=0;i<next.size();i++)if(next.get(i).id().equals(room.id())){next.set(i,room);return new ElysiumRoomLayout(next,active);}throw new IllegalArgumentException("Room removed");}
    ElysiumRoomLayout delete(UUID id){
        var next=new ArrayList<>(rooms);if(!next.removeIf(room->room.id().equals(id)))throw new IllegalArgumentException("Room removed");
        return new ElysiumRoomLayout(next,Objects.equals(active,id)?next.isEmpty()?null:next.get(0).id():active);
    }
    private static String title(String name){
        String clean=Objects.requireNonNull(name).strip();if(clean.isEmpty()||clean.codePointCount(0,clean.length())>80||clean.codePoints().anyMatch(Character::isISOControl))throw new IllegalArgumentException("Name must contain 1–80 visible characters");return clean;
    }
    String encode()throws IOException{
        ByteArrayOutputStream bytes=new ByteArrayOutputStream();try(DataOutputStream out=new DataOutputStream(bytes)){
            out.writeInt(1);out.writeInt(rooms.size());if(active!=null)writeId(out,active);
            for(Room room:rooms){writeId(out,room.id());out.writeUTF(room.name());writePoint(out,room.resident());out.writeByte(room.stations().size());for(Station station:Station.values())if(room.stations().containsKey(station)){out.writeUTF(station.name());writePoint(out,room.stations().get(station));}}
        }return Base64.getEncoder().encodeToString(bytes.toByteArray());
    }
    static ElysiumRoomLayout decode(String saved)throws IOException{
        if(saved==null)return empty();try(DataInputStream in=new DataInputStream(new ByteArrayInputStream(Base64.getDecoder().decode(saved)))){
            if(in.readInt()!=1)throw new IOException("Unrecognized room layout format");int count=in.readInt();if(count<0||count>in.available()/23)throw new IOException("Invalid room count");UUID active=count==0?null:readId(in);ArrayList<Room> rooms=new ArrayList<>();
            for(int i=0;i<count;i++){UUID id=readId(in);String name=in.readUTF();Point resident=readPoint(in);int n=in.readUnsignedByte();if(n>Station.values().length)throw new IOException("Invalid stations");var stations=new EnumMap<Station,Point>(Station.class);for(int j=0;j<n;j++)if(stations.put(Station.valueOf(in.readUTF()),readPoint(in))!=null)throw new IOException("Repeated station");rooms.add(new Room(id,name,resident,stations));}
            if(in.read()!=-1)throw new IOException("Unexpected room data");return new ElysiumRoomLayout(rooms,active);
        }catch(IllegalArgumentException ex){throw new IOException("Invalid room layout",ex);}
    }
    private static void writeId(DataOutputStream out,UUID id)throws IOException{out.writeLong(id.getMostSignificantBits());out.writeLong(id.getLeastSignificantBits());}
    private static UUID readId(DataInputStream in)throws IOException{return new UUID(in.readLong(),in.readLong());}
    private static void writePoint(DataOutputStream out,Point point)throws IOException{out.writeShort(point.x());out.writeShort(point.y());}
    private static Point readPoint(DataInputStream in)throws IOException{return new Point(in.readUnsignedShort(),in.readUnsignedShort());}
}
