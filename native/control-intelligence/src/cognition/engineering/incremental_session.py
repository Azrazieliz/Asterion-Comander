"""Input-stream runtime for an actual source-invented incremental program.
The memo exists only inside this owner-started session. It is not accepted
from JSON input, persisted, shared, or used to authorize an external action.
"""
import argparse, copy, json, pathlib, sys, threading
from interfaces import shape
from incremental_kernel import solve
CONTRACT=json.loads(pathlib.Path(__file__).with_name('incremental_source_architecture.json').read_text(encoding='utf-8'))
class IncrementalSession:
    def __init__(self,max_entries,max_cache_bytes):
        if type(max_entries) is not int or not 1<=max_entries<2**63:raise ValueError('explicit positive native cache entry extent required')
        if type(max_cache_bytes) is not int or not 2<=max_cache_bytes<2**63:raise ValueError("explicit positive cache byte extent required")
        self._extent=max_entries;self._max_bytes=max_cache_bytes;self._entries=[];self._generation=0;self._lock=threading.Lock()
    def update(self,value):
        if not shape(CONTRACT['actualOriginalInputShape'],value):raise ValueError('original typed source input mismatch')
        with self._lock:
            generation=self._generation+1
            if generation>=2**63:raise ValueError('start a new original incremental session')
            result=solve({'sourceInput':value,'entries':self._entries,'maxEntries':self._extent,'generation':generation})
            output=result['output'];entries=result['entries']
            if not shape(CONTRACT['actualOriginalOutputShape'],output) or not isinstance(entries,list) or len(entries)>self._extent:raise ValueError('incremental source output or cache extent mismatch')
            # Only commit a successful native pure computation. Returned
            # application values cannot mutate internal owned memo records.
            retained=[];used=2
            for entry in reversed(entries):
                size=len(json.dumps(entry,ensure_ascii=False,allow_nan=False,separators=(",",":")).encode("utf-8"))+1
                if used+size>self._max_bytes:break
                retained.append(entry);used+=size
            self._entries=copy.deepcopy(list(reversed(retained)));self._generation=generation
            return {'output':copy.deepcopy(output),'cacheHits':result['cacheHits'],'cacheMisses':result['cacheMisses'],'priorInputCacheHits':result['priorInputCacheHits'],'retainedEntries':len(self._entries),'retainedCacheWireBytesUpperBound':used,'sessionGeneration':generation}
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--max-entries',type=int,required=True);parser.add_argument('--max-cache-bytes',type=int,required=True);args=parser.parse_args();session=IncrementalSession(args.max_entries,args.max_cache_bytes)
    for line in sys.stdin:
        try:result=session.update(json.loads(line,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('finite source JSON required'))));print(json.dumps(result,ensure_ascii=False,allow_nan=False),flush=True)
        except Exception as error:print(json.dumps({'error':str(error),'cacheUnchanged':True}),flush=True)
if __name__=='__main__':main()
