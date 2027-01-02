"""Actual read-only DOM candidate script and native direct-URL admission."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class PageDownloadBatchTest(unittest.TestCase):
    def test_paged_rendered_direct_candidates_without_hidden_or_drm_sources(self):
        node=shutil.which("node")
        if not node:self.skipTest("Node required for inert DOM fixture")
        source=(SRC/"BrowserPageDownloadBatch.java").read_text()
        script=source.split('private static final String SCRIPT="""',1)[1].split('""";',1)[0]
        fixture=r"""
const vm=require('vm'),script=process.argv[1];
function element(tag,props={}){return {tagName:tag.toUpperCase(),nodeType:1,isConnected:true,parentElement:null,
  getClientRects(){return [{width:20,height:20}]},getAttribute(k){return this.attrs?.[k]||null},
  hasAttribute(k){return Object.hasOwn(this.attrs||{},k)},style:{display:'block',visibility:'visible',opacity:'1'},...props};}
const hidden=element('div',{style:{display:'none',visibility:'visible',opacity:'1'}});
const visibleVideo=element('video',{currentSrc:'https://example.test/clip.mp4',readyState:2,title:'Video'});
const protectedVideo=element('video',{currentSrc:'https://example.test/protected.mp4',readyState:2,mediaKeys:{}});
const blobVideo=element('video',{currentSrc:'blob:https://example.test/private',readyState:2});
const nodes=[
 element('a',{href:'https://example.test/file.pdf#section',attrs:{download:'file.pdf'},innerText:'File'}),
 element('img',{currentSrc:'https://example.test/photo.png',naturalWidth:80,alt:'Photo'}),
 element('img',{currentSrc:'https://example.test/hidden.png',naturalWidth:80,parentElement:hidden}),
 element('img',{currentSrc:'https://example.test/unloaded.png',naturalWidth:0}),
 element('img',{currentSrc:'https://example.test/zero.png',naturalWidth:1,getClientRects(){return [{width:0,height:0}]}}),
 visibleVideo,protectedVideo,blobVideo,
 element('track',{parentElement:visibleVideo,src:'https://example.test/subs.vtt',kind:'captions',label:'English'}),
 element('track',{parentElement:protectedVideo,src:'https://example.test/protected.vtt',kind:'subtitles'}),
 element('track',{parentElement:blobVideo,src:'https://example.test/hidden.vtt',kind:'subtitles'}),
 element('audio',{currentSrc:'https://example.test/sound.ogg',readyState:1}),
 element('a',{href:'https://user:pass@example.test/secret',innerText:'Secret'}),
 element('a',{href:'javascript:alert(1)',innerText:'Script'}),
 element('a',{href:'https://example.test/plain',innerText:'Plain'}),
 element('a',{href:'https://example.test/offscreen',innerText:'Rendered below viewport'}),
 element('a',{href:'https://example.test/next-window',innerText:'Second page'}),
 element('img',{currentSrc:'data:image/png;base64,abc',naturalWidth:1})];
const context={URL,document:{baseURI:'https://example.test/home',querySelectorAll(select){if(select!=='a[href],img,video,audio,track[src]')throw Error('wrong scope');return nodes;}},
 location:{href:'https://example.test/home'},getComputedStyle(n){return n.style;}};
const result=[];
for(const from of [0,16])result.push(JSON.parse(vm.runInNewContext(script.replace('__ASTERION_OFFSET__',String(from)),context)));
process.stdout.write(JSON.stringify(result));
"""
        proc=subprocess.run([node,"-e",fixture,script],check=True,capture_output=True,text=True,timeout=15)
        first,second=json.loads(proc.stdout)
        self.assertEqual((first["from"],first["next"],first["total"]),(0,16,18))
        self.assertEqual((second["from"],second["next"],second["total"]),(16,18,18))
        items={r["url"]:r["kind"] for page in [first,second] for r in page["items"]}
        self.assertEqual(items,{
            "https://example.test/file.pdf":"file",
            "https://example.test/photo.png":"image",
            "https://example.test/clip.mp4":"video",
            "https://example.test/subs.vtt":"subtitle",
            "https://example.test/sound.ogg":"audio",
            "https://example.test/plain":"link",
            "https://example.test/offscreen":"link",
            "https://example.test/next-window":"link",
        })

    def test_actual_native_url_admission_never_exposes_query_in_picker(self):
        compiler,runtime=shutil.which("javac"),shutil.which("java")
        jar=os.environ.get("CONTROL_ANDROID_JAR")
        if not compiler or not runtime or not jar or not Path(jar).is_file():
            self.skipTest("JDK and CONTROL_ANDROID_JAR required")
        with tempfile.TemporaryDirectory() as work:
            runner=Path(work)/"BatchProof.java"
            runner.write_text(r"""package com.asterion.control;
class BatchProof{
 static void check(boolean value){if(!value)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
    var item=BrowserPageDownloadBatch.admit("https://example.test/path?secret=hidden","image","Owner image");
    check(item!=null&&item.matches("IMAGE")&&item.matches("example.test"));
    check(!item.display().contains("secret=hidden")&&item.url().contains("secret=hidden"));
    for(String url:new String[]{"data:image/png;base64,a","blob:https://example.test/a","http://user:pass@example.test/a","https://example.test/a#fragment","https://hidden.onion/a"})
      check(BrowserPageDownloadBatch.admit(url,"file","")==null);
    check(BrowserPageDownloadBatch.admit("https://example.test/a","hidden","")==null);
    check(BrowserPageDownloadBatch.admit("https://example.test/a","subtitle","English")!=null);
    System.out.println("Exact direct URL and picker identity checks passed");
 }
}
""",encoding="utf-8")
            names=["BrowserPageDownloadBatch.java","BrowserNavigationPolicy.java","BrowserResearchText.java","TorRoutePolicy.java","TorAddressPolicy.java"]
            subprocess.run([compiler,"-cp",jar,"-d",work,str(runner),*[str(SRC/name) for name in names]],check=True,timeout=30)
            subprocess.run([runtime,"-cp",work+os.pathsep+jar,"com.asterion.control.BatchProof"],check=True,timeout=15)

    def test_real_owner_batch_route_and_review_path(self):
        browser=(SRC/"BrowserActivity.java").read_text()
        batch=browser[browser.index("private void choosePageBatchDownloads("):browser.index("private static String browserDownloadName(")]
        self.assertIn("selectedDownloadStillCurrent",browser)
        self.assertIn("scanPageBatch(scope,current->",batch)
        self.assertIn("renewed.size()!=chosen.size()",batch)
        self.assertIn("Authorize selected page downloads?",batch)
        self.assertIn("BrowserDownloadRouteClient.matches",batch)
        self.assertIn("pageBatchDispatchCurrent(run)",batch)
        self.assertIn("BrowserOriginDownload.save",batch)
        self.assertIn("manager.enqueue(request)",batch)
        self.assertNotIn('addRequestHeader("Cookie"',batch)
        self.assertNotIn("AppBridge",batch)
        self.assertIn("run.cancelled::get",batch)
        source=(SRC/"BrowserOriginDownload.java").read_text()
        self.assertIn("reviewedCookieDigest.equals(BrowserResearchText.sha(cookie))",source)

if __name__=="__main__":unittest.main()
