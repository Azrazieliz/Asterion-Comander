"""Execute the production cancellation decision against independently changing provider states."""
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"
HARNESS="""package com.asterion.control;
import java.util.ArrayDeque;
import java.util.List;
import static com.asterion.control.BrowserManagedDownloadCancellation.*;
class CancelProof {
  static class Peer implements Provider {
    ArrayDeque<Status> status; int count, removed;
    Peer(int count,Status... states){this.count=count;status=new ArrayDeque<>(List.of(states));}
    public Status status(long id){if(id!=42)throw new AssertionError("wrong identity");return status.remove();}
    public int remove(long id){if(id!=42)throw new AssertionError("wrong identity");removed++;return count;}
  }
  static void check(boolean yes){if(!yes)throw new AssertionError();}
  public static void main(String[] args)throws Exception{
    Peer normal=new Peer(1,Status.ACTIVE,Status.ACTIVE,Status.ABSENT);
    check(cancel(42,()->true,normal)==Result.CANCELLED&&normal.removed==1);
    Peer finished=new Peer(1,Status.ACTIVE,Status.TERMINAL);
    check(cancel(42,()->true,finished)==Result.NO_LONGER_ACTIVE&&finished.removed==0);
    Peer stale=new Peer(1,Status.ACTIVE);
    int[] n={0};
    check(cancel(42,()->++n[0]==1,stale)==Result.NO_LONGER_ACTIVE&&stale.removed==0);
    Peer unconfirmed=new Peer(0,Status.ACTIVE,Status.ACTIVE);
    check(cancel(42,()->true,unconfirmed)==Result.UNCONFIRMED&&unconfirmed.removed==1);
    Peer stillPresent=new Peer(1,Status.ACTIVE,Status.ACTIVE,Status.ACTIVE);
    check(cancel(42,()->true,stillPresent)==Result.UNCONFIRMED&&stillPresent.removed==1);
    Peer unknown=new Peer(1,Status.UNKNOWN);
    check(cancel(42,()->true,unknown)==Result.NO_LONGER_ACTIVE&&unknown.removed==0);
    Peer terminal=new Peer(1,Status.TERMINAL);
    check(cancel(42,()->true,terminal)==Result.NO_LONGER_ACTIVE&&terminal.removed==0);
    System.out.println("7 cancellation paths passed");
  }
}"""
class CancellationTest(unittest.TestCase):
    def test_exact_cancellation(self):
        with tempfile.TemporaryDirectory() as d:
            target=Path(d)/"CancelProof.java"
            target.write_text(HARNESS)
            subprocess.run(["javac","-d",d,str(SRC/"BrowserManagedDownloadCancellation.java"),str(target)],check=True)
            subprocess.run(["java","-cp",d,"com.asterion.control.CancelProof"],check=True)
if __name__=="__main__":
    unittest.main()
