"""Exact camera preview handoff + bounded decoded-source lifetime.
These are host/source checks, not physical camera/perception qualification."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
NATIVE=Path(__file__).resolve().parents[2]/"native/control-intelligence/src/cognition/workspace/evidence.rs"

class CameraSourceContinuity(unittest.TestCase):
    def test_exact_preview_handoff_and_working_raster_disposal(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest=Path(output)
            (dest/"Uri.java").write_text("package android.net; public class Uri {}")
            (dest/"SystemClock.java").write_text("package android.os; public class SystemClock{public static long elapsedRealtime(){return System.nanoTime()/1000000;}}")
            source=(SRC/"ElysiumCameraSource.java").read_text()
            working=source[source.index("static final class WorkingRaster"):source.index("    record Admission(")]
            (dest/"RasterHost.java").write_text("""package com.asterion.control; import java.util.Arrays;
                final class OnDeviceVisionImage {String sha256="exact";int originalWidth=2,originalHeight=1,width=2,height=1;byte[] rgb={1,2,3,4,5,6};}
                final class ProjectSourceText{static long availableHeap(){return 128L<<20;}}
                public class RasterHost {"""+working+"""
                    static void require(boolean v){if(!v)throw new AssertionError();}
                    public static void main(String[] args)throws Exception{
                        OnDeviceVisionImage original=new OnDeviceVisionImage();var working=new WorkingRaster(original);
                        byte[] copy=working.copy();require(Arrays.equals(copy,original.rgb));copy[0]=0;require(working.copy()[0]==1);
                        java.lang.reflect.Field field=WorkingRaster.class.getDeclaredField("rgb");field.setAccessible(true);byte[] retained=(byte[])field.get(working);
                        working.close();working.close();require(working.copy()==null&&Arrays.equals(retained,new byte[6])&&original.rgb[0]==1);
                    }
                }""")
            subprocess.run([javac,"-d",output,str(dest/"Uri.java"),str(dest/"SystemClock.java"),str(dest/"RasterHost.java"),str(SRC/"ElysiumCameraHandoff.java"),str(Path(__file__).resolve().parent/"ElysiumCameraHandoffHost.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.ElysiumCameraHandoffHost"],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.RasterHost"],check=True,timeout=30)
    def test_production_preview_identity_and_followup_raw_source(self):
        activity=(SRC/"AssistantActivity.java").read_text()
        self.assertIn("ElysiumCameraPreview.open",activity)
        self.assertIn("approve.setEnabled(false)",activity)
        self.assertIn("photoPreview.getGlobalVisibleRect",activity)
        self.assertIn("previewProof.set(observed)",activity)
        self.assertIn("selectedPreview",activity)
        collector=(SRC/"ElysiumCameraSource.java").read_text()
        self.assertIn("!actual.encodedSha256().equals(preview.encodedSha256())",collector)
        self.assertIn("!actual.rasterSha256().equals(preview.decodedSha256())",collector)
        self.assertIn("ControlCameraCaptureProvider.discard(app,photo.uri())",collector)
        lease=(SRC/"ElysiumScreenUnderstanding.java").read_text()
        follow=lease[lease.index("private void enrichCameraPhoto("):lease.index("private final LinkedHashMap<String,JSONObject> canonicalOwnerSources")]
        self.assertIn("ControlSourceVisualObjectiveEvidence.inspectDecoded(rgb,raster.width,raster.height,raster.pin,question,stop)",follow)
        self.assertIn("ControlSourceVisualObjectiveEvidence.bindSameRaster",follow)
        self.assertIn("CURRENT_CAMERA_PHOTOS.replace(conversation(),selected,successor)",follow)
        self.assertIn("Arrays.fill(rgb,(byte)0)",follow)
        self.assertNotIn("CaptureService.currentFrame",follow)
        self.assertIn("cameraPin=null;wipeCameraRaster()",lease)
        native=NATIVE.read_text();self.assertIn("asterion.control.elysium-foreground-camera-photo/2",native)
        self.assertIn('b["actualPreviewEncodedSourceSha256"]!=b["actualEncodedCameraOutputSha256"]',native)
        self.assertIn('b["ownerSawOrUnderstoodPhotoEstablished"]!=false',native)
if __name__=="__main__":unittest.main()
