package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.WindowManager;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.util.UUID;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
import java.util.function.Function;
import java.util.function.Supplier;

/** A local interactive room floor plan, not a second embodiment engine. All
 * displayed Character pixels borrow the current explicit foreground selection.
 * Stations navigate to real existing reviewed surfaces; no operation runs on entry. */
final class ElysiumRoomPanel {
    record Resident(ElysiumCharacter.Selected selected,Bitmap pixels){}
    private final Activity owner;
    private final SharedPreferences prefs;
    private final BooleanSupplier active,quiet;
    private final Supplier<Resident> character;
    private final Supplier<ElysiumPresenceView.Frame> cognitive;
    private final Consumer<ElysiumRoomLayout.Station> navigate;
    private final Function<ElysiumPresenceView,NativeVoiceTurnPanel> converse;
    private NativeVoiceTurnPanel dialogue;
    private final Consumer<String> notice;
    private AlertDialog window,editor;
    private ElysiumRoomLayout layout;
    private LinearLayout content;
    private Floor floor;
    private ImageView image;
    private ElysiumPresenceView procedural;
    private TextView residentLabel;
    private Resident borrowed;
    private final android.os.Handler ui=new android.os.Handler(android.os.Looper.getMainLooper());
    private final Runnable tick=new Runnable(){public void run(){if(!current()){close();return;}refresh();ui.postDelayed(this,500);}};
    ElysiumRoomPanel(Activity owner,BooleanSupplier active,BooleanSupplier quiet,Supplier<Resident> character,
        Supplier<ElysiumPresenceView.Frame> cognitive,Consumer<ElysiumRoomLayout.Station> navigate,Function<ElysiumPresenceView,NativeVoiceTurnPanel> converse,Consumer<String> notice){
        this.owner=owner;this.active=active;this.quiet=quiet;this.character=character;this.cognitive=cognitive;this.navigate=navigate;this.converse=converse;this.notice=notice;
        prefs=owner.getSharedPreferences("elysium_virtual_rooms",Context.MODE_PRIVATE);
    }
    void open(){
        if(!active.getAsBoolean()||window!=null)return;
        try{layout=ElysiumRoomLayout.decode(prefs.getString("layout",null));}catch(Exception invalid){notice.accept("The saved room layout is unreadable. It has not been overwritten.");return;}
        content=DesignSystem.vertical(owner);content.setPadding(dp(15),dp(10),dp(15),dp(15));ScrollView scroll=new ScrollView(owner);scroll.addView(content);
        AlertDialog shown=new AlertDialog.Builder(owner).setTitle("Elysium · environments").setView(scroll).setNegativeButton("Close",null).create();
        window=shown;shown.setOnDismissListener(d->{if(window==shown)close();});shown.show();secure(shown);render();ui.post(tick);
    }
    private void secure(AlertDialog dialog){if(dialog.getWindow()!=null)dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);}
    private boolean current(){return window!=null&&window.isShowing()&&active.getAsBoolean();}
    void close(){
        ui.removeCallbacks(tick);closeDialogue();clearBorrow();if(editor!=null){AlertDialog old=editor;editor=null;old.dismiss();}if(window!=null){AlertDialog old=window;window=null;old.dismiss();}content=null;floor=null;layout=null;procedural=null;residentLabel=null;
    }
    private void closeDialogue(){NativeVoiceTurnPanel old=dialogue;dialogue=null;try{if(old!=null)old.close();}catch(RuntimeException|LinkageError unavailable){/* room pixels and layout still retire */}}
    private void clearBorrow(){borrowed=null;if(image!=null){image.setImageDrawable(null);image=null;}}
    private int dp(float v){return DesignSystem.dp(owner,v);}
    private TextView control(String label,Runnable action){TextView v=DesignSystem.text(owner,label,14,DesignSystem.TEXT,true);v.setGravity(Gravity.CENTER);v.setMinHeight(dp(48));v.setPadding(dp(8),dp(8),dp(8),dp(8));DesignSystem.clickable(v,owner,DesignSystem.SURFACE2,DesignSystem.EDGE,12);v.setFocusable(true);v.setOnClickListener(t->{if(current())action.run();});return v;}
    private void gap(LinearLayout parent,int height){parent.addView(new View(owner),new LinearLayout.LayoutParams(1,dp(height)));}
    private void update(ElysiumRoomLayout next){
        if(!current())return;try{if(!prefs.edit().putString("layout",next.encode()).commit())throw new java.io.IOException("Storage unavailable");layout=next;render();}
        catch(Exception unavailable){notice.accept("Room changes could not be saved.");render();}
    }
    private void child(AlertDialog next){if(!current())return;if(editor!=null)editor.dismiss();editor=next;next.setOnDismissListener(d->{if(editor==next)editor=null;});next.show();secure(next);}
    private boolean same(UUID room){return current()&&room.equals(layout.active);}
    private void rename(boolean create){
        UUID room=layout.active;EditText name=new EditText(owner);name.setSingleLine(true);name.setHint("Room name");if(!create)name.setText(layout.current().name());
        AlertDialog next=new AlertDialog.Builder(owner).setTitle(create?"Create environment":"Rename environment").setView(name).setNegativeButton("Cancel",null).setPositiveButton("Save",null).create();child(next);
        next.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{if(!current()||!create&&!same(room)){next.dismiss();return;}try{ElysiumRoomLayout replacement=create?layout.add(name.getText().toString()):layout.replace(layout.current().renamed(name.getText().toString()));next.dismiss();update(replacement);}catch(IllegalArgumentException invalid){name.setError(invalid.getMessage());}});
    }
    private void choose(){String[] names=layout.rooms.stream().map(ElysiumRoomLayout.Room::name).toArray(String[]::new);UUID[] ids=layout.rooms.stream().map(ElysiumRoomLayout.Room::id).toArray(UUID[]::new);child(new AlertDialog.Builder(owner).setTitle("Enter environment").setItems(names,(d,i)->{if(current())update(layout.select(ids[i]));}).setNegativeButton("Cancel",null).create());}
    private void delete(){var room=layout.current();child(new AlertDialog.Builder(owner).setTitle("Remove environment?").setMessage("Remove this room and its layout only. No Character, Knowledge, Work or laboratory data is deleted.").setNegativeButton("Cancel",null).setPositiveButton("Remove",(d,w)->{if(same(room.id()))update(layout.delete(room.id()));}).create());}
    private void addStation(){var room=layout.current();var missing=java.util.Arrays.stream(ElysiumRoomLayout.Station.values()).filter(s->!room.stations().containsKey(s)).toArray(ElysiumRoomLayout.Station[]::new);if(missing.length==0)return;String[] labels=java.util.Arrays.stream(missing).map(s->s.label).toArray(String[]::new);child(new AlertDialog.Builder(owner).setTitle("Add interactive station").setItems(labels,(d,i)->{if(same(room.id()))update(layout.replace(layout.current().stationed(missing[i],new ElysiumRoomLayout.Point(500,350))));}).setNegativeButton("Cancel",null).create());}
    private void menu(ElysiumRoomLayout.Station station,UUID room){if(!same(room))return;String[] actions=station==null?new String[]{"Move resident"}:new String[]{"Move station","Remove station"};child(new AlertDialog.Builder(owner).setTitle(station==null?"Elysium":station.label).setItems(actions,(d,i)->{if(!same(room))return;if(i==0)moveChoice(station,room);else update(layout.replace(layout.current().remove(station)));}).setNegativeButton("Cancel",null).create());}
    private void moveChoice(ElysiumRoomLayout.Station station,UUID room){String[] positions={"Top left","Top centre","Top right","Middle left","Centre","Middle right","Bottom left","Bottom centre","Bottom right"};child(new AlertDialog.Builder(owner).setTitle("Choose position").setItems(positions,(d,i)->{if(same(room))move(station,room,new ElysiumRoomLayout.Point((i%3)*500,(i/3)*500));}).setNegativeButton("Cancel",null).create());}
    private void move(ElysiumRoomLayout.Station station,UUID room,ElysiumRoomLayout.Point where){if(same(room))update(layout.replace(layout.current().move(station,where)));}
    private void openStation(ElysiumRoomLayout.Station station,UUID room){
        if(!same(room)||station!=null&&!layout.current().stations().containsKey(station))return;
        if(station==null){
            // Voice belongs to this resident's current foreground presentation;
            // keep the same room and borrowed Character lease behind the dialog.
            // Closing/interruption never opens or re-arms a microphone turn.
            if(dialogue!=null&&!dialogue.closed())return;
            if(procedural!=null)dialogue=converse.apply(procedural);
            return;
        }
        close();if(active.getAsBoolean())navigate.accept(station);
    }
    private void render(){
        if(!current())return;clearBorrow();procedural=null;residentLabel=null;floor=null;content.removeAllViews();
        content.addView(DesignSystem.text(owner,"Design environments for the same Control intelligence. Rooms retain only your geometry, never Character files, conversations or activity.",13,DesignSystem.MUTED,false));gap(content,12);
        var room=layout.current();if(room==null){content.addView(control("Create environment",()->rename(true)));return;}
        LinearLayout row=DesignSystem.horizontal(owner);row.addView(control(room.name()+"  ▾",this::choose),new LinearLayout.LayoutParams(0,-2,1));row.addView(control("+ Room",()->rename(true)),new LinearLayout.LayoutParams(-2,-2));content.addView(row);gap(content,10);
        TextView hint=DesignSystem.text(owner,"Drag the resident and stations to arrange the space. Tap a station to open its real workspace. Long press to move using a position menu or remove a station.",12,DesignSystem.MUTED,false);content.addView(hint);gap(content,8);
        floor=new Floor(owner);floor.setBackground(DesignSystem.shape(owner,DesignSystem.SURFACE,DesignSystem.EDGE,18));content.addView(floor,new LinearLayout.LayoutParams(-1,dp(350)));
        for(var station:ElysiumRoomLayout.Station.values())if(room.stations().containsKey(station)){
            View tile=control(station.label,()->openStation(station,room.id()));floor.put(tile,room.stations().get(station),dp(88),dp(54));bindDrag(tile,station,room.id());
        }
        FrameLayout resident=new FrameLayout(owner);resident.setFocusable(true);image=new ImageView(owner);image.setScaleType(ImageView.ScaleType.FIT_CENTER);resident.addView(image,new FrameLayout.LayoutParams(-1,-1));procedural=new ElysiumPresenceView(owner,ElysiumPresenceView.Surface.WORKSPACE);procedural.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);resident.addView(procedural,new FrameLayout.LayoutParams(-1,-1));resident.setOnClickListener(v->openStation(null,room.id()));floor.put(resident,room.resident(),dp(106),dp(145));bindDrag(resident,null,room.id());
        gap(content,8);residentLabel=DesignSystem.text(owner,"",12,DesignSystem.MUTED,false);content.addView(residentLabel);gap(content,10);
        LinearLayout edit=DesignSystem.horizontal(owner);edit.addView(control("Rename",()->rename(false)),new LinearLayout.LayoutParams(0,-2,1));edit.addView(control("Remove room",this::delete),new LinearLayout.LayoutParams(0,-2,1));content.addView(edit);if(room.stations().size()<ElysiumRoomLayout.Station.values().length){gap(content,8);content.addView(control("Add station",this::addStation));}
        refresh();
    }
    void refresh(){
        if(!current()||image==null||procedural==null||residentLabel==null)return;
        if(dialogue!=null&&dialogue.closed())dialogue=null;
        Resident next=character.get();
        if(next!=null&&(next.pixels()==null||next.pixels().isRecycled()||next.selected()==null))next=null;
        if(!java.util.Objects.equals(borrowed,next)){borrowed=next;image.setImageBitmap(next==null?null:next.pixels());}
        image.setVisibility(next==null?View.GONE:View.VISIBLE);procedural.setVisibility(next==null?View.VISIBLE:View.GONE);if(next==null)procedural.bindFrame(cognitive.get(),quiet.getAsBoolean());
        String status=next==null?"No live Character source selected. Showing Control's existing procedural presence.":"Live selected Character: "+next.selected().displayName()+" · current verified projection (not a rigged 3D room model).";
        if(!status.contentEquals(residentLabel.getText()))residentLabel.setText(status);
        ((View)image.getParent()).setContentDescription("Elysium resident. Tap for shared native conversation. Close speech to return to this room. Long press to move. "+status);
    }
    private void bindDrag(View tile,ElysiumRoomLayout.Station station,UUID room){
        tile.setOnLongClickListener(v->{menu(station,room);return true;});
        // Child view remains accessible via click/long-click while physical drag
        // changes its actual spatial coordinate in the persistent layout.
        tile.setOnTouchListener(new View.OnTouchListener(){float downX,downY,startX,startY;boolean dragging;int pointer=-1;final int slop=ViewConfiguration.get(owner).getScaledTouchSlop();
            public boolean onTouch(View v,MotionEvent event){if(!same(room))return true;switch(event.getActionMasked()){
                case MotionEvent.ACTION_DOWN:pointer=event.getPointerId(0);downX=event.getRawX();downY=event.getRawY();startX=v.getX();startY=v.getY();dragging=false;v.getParent().requestDisallowInterceptTouchEvent(true);return false;
                case MotionEvent.ACTION_MOVE:if(pointer<0||event.findPointerIndex(pointer)!=0)return true;float dx=event.getRawX()-downX,dy=event.getRawY()-downY;if(!dragging&&Math.hypot(dx,dy)>slop){dragging=true;v.cancelLongPress();v.setPressed(false);v.getParent().requestDisallowInterceptTouchEvent(true);}if(dragging&&floor!=null){v.setX(Math.max(0,Math.min(floor.getWidth()-v.getWidth(),startX+dx)));v.setY(Math.max(0,Math.min(floor.getHeight()-v.getHeight(),startY+dy)));return true;}return false;
                case MotionEvent.ACTION_UP:if(pointer<0)return true;v.getParent().requestDisallowInterceptTouchEvent(false);if(dragging&&floor!=null){v.getParent().requestDisallowInterceptTouchEvent(false);dragging=false;pointer=-1;move(station,room,ElysiumRoomLayout.Point.fraction(v.getX()/Math.max(1,floor.getWidth()-v.getWidth()),v.getY()/Math.max(1,floor.getHeight()-v.getHeight())));return true;}pointer=-1;return false;
                case MotionEvent.ACTION_CANCEL:case MotionEvent.ACTION_POINTER_DOWN:if(dragging){v.setX(startX);v.setY(startY);}v.cancelLongPress();v.setPressed(false);v.getParent().requestDisallowInterceptTouchEvent(false);pointer=-1;dragging=false;return true;
                default:return false;
            }}
        });
    }
    private final class Floor extends FrameLayout {
        final java.util.IdentityHashMap<View,ElysiumRoomLayout.Point> positions=new java.util.IdentityHashMap<>();final Paint grid=new Paint(Paint.ANTI_ALIAS_FLAG);
        Floor(Context context){super(context);setWillNotDraw(false);setClipChildren(true);}
        void put(View item,ElysiumRoomLayout.Point p,int w,int h){positions.put(item,p);addView(item,new FrameLayout.LayoutParams(w,h));}
        @Override protected void onLayout(boolean changed,int left,int top,int right,int bottom){super.onLayout(changed,left,top,right,bottom);for(var e:positions.entrySet()){View v=e.getKey();var p=e.getValue();v.setX(Math.max(0,getWidth()-v.getWidth())*p.x()/1000f);v.setY(Math.max(0,getHeight()-v.getHeight())*p.y()/1000f);}}
        @Override protected void onDraw(Canvas canvas){super.onDraw(canvas);grid.setColor((DesignSystem.EDGE&0xffffff)|0x55000000);grid.setStrokeWidth(1);int spacing=dp(28);for(int x=spacing;x<getWidth();x+=spacing)canvas.drawLine(x,0,x,getHeight(),grid);for(int y=spacing;y<getHeight();y+=spacing)canvas.drawLine(0,y,getWidth(),y,grid);}
    }
}
