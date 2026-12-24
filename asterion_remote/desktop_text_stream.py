"""One focus-bound, exact UTF-8 staging transaction for long desktop text."""
from __future__ import annotations
import codecs, hashlib, tempfile

class DesktopTextUpload:
    def __init__(self, focus, *, expected_bytes=None, expected_sha=None):
        if focus is None: raise ValueError("No verifiable Windows keyboard focus")
        if expected_bytes is not None and (type(expected_bytes) is not int or expected_bytes<0):raise ValueError("Invalid text byte extent")
        if expected_sha is not None and (not isinstance(expected_sha,str) or len(expected_sha)!=64 or any(c not in "0123456789abcdef" for c in expected_sha)):raise ValueError("Invalid text digest")
        self.focus=focus
        self.expected_bytes=expected_bytes;self.expected_sha=expected_sha
        self.file=tempfile.SpooledTemporaryFile(max_size=1<<20,mode="w+b")
        self.decoder=codecs.getincrementaldecoder("utf-8")("strict")
        self.sha=hashlib.sha256();self.size=0;self.characters=0;self.sequence=0;self.complete=False;self.closed=False
    def add(self,data,sequence=None):
        if self.closed or self.complete or not isinstance(data,bytes):raise ValueError("Text upload is not active")
        if sequence is not None and (type(sequence) is not int or sequence!=self.sequence):raise ValueError("Text upload sequence mismatch")
        if self.expected_bytes is not None and self.size+len(data)>self.expected_bytes:raise ValueError("Text upload exceeds declared extent")
        decoded=self.decoder.decode(data,final=False)
        self.file.write(data);self.sha.update(data);self.size+=len(data);self.characters+=len(decoded);self.sequence+=1
    def finish(self):
        if self.closed or self.complete:raise ValueError("Text upload is not active")
        self.characters+=len(self.decoder.decode(b"",final=True))
        if self.expected_bytes is not None and self.size!=self.expected_bytes:raise ValueError("Text upload incomplete")
        if self.expected_sha is not None and self.sha.hexdigest()!=self.expected_sha:raise ValueError("Text upload digest mismatch")
        self.file.flush();self.file.seek(0);self.complete=True
    def chunks(self):
        if not self.complete or self.closed:raise ValueError("Text upload is not complete")
        self.file.seek(0);decoder=codecs.getincrementaldecoder("utf-8")("strict")
        while True:
            data=self.file.read(64*1024)
            if not data:break
            text=decoder.decode(data,final=False)
            if text:yield text
        tail=decoder.decode(b"",final=True)
        if tail:yield tail
    def receipt(self):
        if not self.complete:raise ValueError("Text upload is not complete")
        return {"text_bytes":self.size,"text_sha256":self.sha.hexdigest(),"requested_characters":self.characters}
    def close(self):
        if not self.closed:self.closed=True;self.file.close()
