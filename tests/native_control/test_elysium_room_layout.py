"""Owner-authored room geometry state and exact existing surface wiring.
Host layout logic only; no physical rendering or autonomous activity claim."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
class Rooms(unittest.TestCase):
    def test_owner_layout_persists_independent_rooms_and_spatial_stations(self):
        home=os.environ.get('ASTERION_JAVA_HOME') or os.environ.get('JAVA_HOME')
        javac=str(Path(home)/'bin/javac') if home else shutil.which('javac')
        java=str(Path(home)/'bin/java') if home else shutil.which('java')
        if not javac or not java:self.skipTest('JDK required')
        with tempfile.TemporaryDirectory() as output:
            host=Path(output)/'Host.java';host.write_text('''package com.asterion.control;
            public class Host {
             static void require(boolean v){if(!v)throw new AssertionError();}
             public static void main(String[] args)throws Exception {
               var first=ElysiumRoomLayout.empty().add("Studio");var id=first.active;var room=first.current();require(room.stations().size()==3);
               var moved=new ElysiumRoomLayout.Point(37,912);var lab=new ElysiumRoomLayout.Point(800,850);
               first=first.replace(room.move(null,moved).move(ElysiumRoomLayout.Station.LAB,lab).remove(ElysiumRoomLayout.Station.WORK));
               var second=first.add("Laboratoire privé");var other=second.active;require(!other.equals(id)&&second.current().stations().size()==3);
               var restored=ElysiumRoomLayout.decode(second.encode());require(restored.active.equals(other)&&restored.rooms.equals(second.rooms));
               restored=restored.select(id);require(restored.current().resident().equals(moved)&&restored.current().stations().get(ElysiumRoomLayout.Station.LAB).equals(lab)&&!restored.current().stations().containsKey(ElysiumRoomLayout.Station.WORK));
               restored=restored.replace(restored.current().renamed("Room One").stationed(ElysiumRoomLayout.Station.WORK,new ElysiumRoomLayout.Point(500,500)));
               restored=restored.delete(other);require(restored.current().name().equals("Room One")&&restored.rooms.size()==1&&restored.current().stations().size()==3);
               restored=restored.delete(id);require(ElysiumRoomLayout.decode(restored.encode()).current()==null);
               try{ElysiumRoomLayout.decode("broken");throw new AssertionError();}catch(java.io.IOException expected){}
               try{ElysiumRoomLayout.empty().add("  ");throw new AssertionError();}catch(IllegalArgumentException expected){}
               require(ElysiumRoomLayout.Point.fraction(-2,9).equals(new ElysiumRoomLayout.Point(0,1000)));
             }
            }''')
            subprocess.run([javac,'-d',output,str(SRC/'ElysiumRoomLayout.java'),str(host)],check=True,timeout=30)
            subprocess.run([java,'-cp',output,'com.asterion.control.Host'],check=True,timeout=30)
    def test_exact_native_presence_and_existing_authority_routes(self):
        activity=(SRC/'ControlCognitionActivity.java').read_text();panel=(SRC/'ElysiumRoomPanel.java').read_text();picker=(SRC/'ElysiumCharacterPicker.java').read_text();model=(SRC/'ElysiumRoomLayout.java').read_text()
        self.assertIn('characters::roomResident,()->presenceFrame',activity)
        self.assertIn('case WORK->select("Work");case LAB->artifactLab();case KNOWLEDGE->select("Memory");',activity)
        self.assertIn('onPause(){closeElysiumRoom();',activity)
        self.assertIn('selected.revision().equals(library.revision())||!library.current()',picker)
        self.assertIn('!readable(source)',picker)
        self.assertIn('image.setImageDrawable(null)',panel)
        self.assertIn('if(next==null)procedural.bindFrame(cognitive.get(),quiet.getAsBoolean())',panel)
        self.assertIn('FLAG_SECURE',panel)
        self.assertNotIn('Bitmap',model);self.assertNotIn('NativeControlKernel',panel)
        self.assertIn('close();if(active.getAsBoolean())navigate.accept(station);',panel)
    def test_resident_voice_keeps_room_and_retires_on_scope_loss(self):
        activity=(SRC/'ControlCognitionActivity.java').read_text();panel=(SRC/'ElysiumRoomPanel.java').read_text();voice=(SRC/'NativeVoiceTurnPanel.java').read_text()
        entry=panel[panel.index('private void openStation('):panel.index('private void render()')]
        native_dialogue=entry[entry.index('if(station==null)'):entry.index('close();if(active')]
        self.assertIn('if(dialogue!=null&&!dialogue.closed())return;',native_dialogue)
        self.assertIn('dialogue=converse.apply(procedural);',native_dialogue)
        self.assertNotIn('close();',native_dialogue)
        self.assertIn('closeDialogue();clearBorrow();',panel)
        self.assertIn('if(old!=null)old.close();',panel[panel.index('private void closeDialogue()'):panel.index('private void clearBorrow()')])
        self.assertIn('if(dialogue!=null&&dialogue.closed())dialogue=null;',panel)
        self.assertIn('new NativeVoiceTurnPanel(this,resident,characters::roomResident)',activity)
        self.assertIn('if(!"Presence".equals(selection)){closeElysiumRoom();closePresenceVoiceTurn();}',activity)
        self.assertIn('roomResident!=null?"Close · return to room":"Close"',voice)
        self.assertIn('workspacePresence.bindSpeechPresentation(()->exact.presentation(status.epoch()))',voice)
        self.assertIn('boolean closed(){return closed;}',voice)
        self.assertIn('&&roomSourceCurrent(activeSynthesis)',voice)
        self.assertIn('selected.revision().equals(source.revision())',voice)
        self.assertIn('selected.representation().equals(source.representation())',voice)
        self.assertIn('offeredClip=roomResident==null?ElysiumOverlayService.selectedReadbackClip():null;',voice)
        self.assertIn('if(closed)return;closed=true;',voice)
        self.assertIn('retireRuntime();',voice[voice.index('@Override public void close()'):])
if __name__=='__main__':unittest.main()
