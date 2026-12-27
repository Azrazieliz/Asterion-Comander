"""Input-stream runtime for an actual source-invented incremental program.
The memo exists only inside this owner-started session. It is not accepted
from JSON input, persisted, shared, or used to authorize an external action.
"""
import argparse, copy, json, pathlib, sys, threading
from interfaces import shape
from incremental_kernel import solve
CONTRACT=json.loads(pathlib.Path(__file__).with_name('incremental_source_architecture.json').read_text(encoding='utf-8'))
def empty_cache(serial=0):return {'buckets':{},'order':[],'head':0,'size':0,'serial':serial}
def wire_bytes(value):return len(json.dumps(value,ensure_ascii=False,allow_nan=False,separators=(',',':')).encode('utf-8'))
def live_entries(cache):
    if not isinstance(cache,dict) or set(cache)!=set(empty_cache()) or type(cache['head']) is not int or type(cache['size']) is not int or type(cache['serial']) is not int or not isinstance(cache['order'],list) or not isinstance(cache['buckets'],dict) or not 0<=cache['head']<=len(cache['order']) or cache['size']!=len(cache['order'])-cache['head']:raise ValueError('invalid native source memo index')
    indexed={}
    for bucket,rows in cache['buckets'].items():
        if not isinstance(bucket,str) or not isinstance(rows,list):raise ValueError('invalid native callable memo bucket')
        for row in rows:
            if not isinstance(row,dict) or type(row.get('generation')) is not int or row['generation']<=0 or type(row.get('serial')) is not int or not 0<row['serial']<=cache['serial'] or (bucket,row['serial']) in indexed:raise ValueError('invalid native source memo serial')
            indexed[bucket,row['serial']]=row
    result=[];last=0
    for reference in cache['order'][cache['head']:]:
        if not isinstance(reference,dict) or type(reference.get('serial')) is not int or reference['serial']<=last:raise ValueError('invalid native source memo ordering')
        key=(reference.get('bucket'),reference['serial']);last=reference['serial']
        if key not in indexed:raise ValueError('native source memo order missing procedure result')
        result.append((key[0],indexed.pop(key)))
    if indexed:raise ValueError('native source memo bucket contains unindexed result')
    return result
def trim_cache(cache,max_bytes):
    rows=live_entries(cache);base=empty_cache(cache['serial']);used=wire_bytes(base);retained=[]
    # Conservative per-entry wire accounting avoids repeated serializing
    # a large memo when evicting old results. Rebuild exact live FIFO once.
    for bucket,row in reversed(rows):
        reference={'bucket':bucket,'serial':row['serial']};size=wire_bytes(row)+wire_bytes(reference)+wire_bytes(bucket)+6
        if used+size>max_bytes:break
        retained.append((bucket,row));used+=size
    for bucket,row in reversed(retained):
        base['buckets'].setdefault(bucket,[]).append(row);base['order'].append({'bucket':bucket,'serial':row['serial']})
    base['size']=len(retained)
    actual=wire_bytes(base)
    if actual>max_bytes:base=empty_cache();actual=wire_bytes(base)
    return base,actual
class IncrementalSession:
    def __init__(self,max_entries,max_cache_bytes):
        if type(max_entries) is not int or not 1<=max_entries<2**63:raise ValueError('explicit positive native cache entry extent required')
        if type(max_cache_bytes) is not int or not wire_bytes(empty_cache())<=max_cache_bytes<2**63:raise ValueError("explicit positive cache byte extent required")
        self._extent=max_entries;self._max_bytes=max_cache_bytes;self._entries=empty_cache();self._generation=0;self._lock=threading.Lock()
    def update(self,value):
        if not shape(CONTRACT['actualOriginalInputShape'],value):raise ValueError('original typed source input mismatch')
        with self._lock:
            generation=self._generation+1
            if generation>=2**63:raise ValueError('start a new original incremental session')
            result=solve({'sourceInput':value,'entries':self._entries,'maxEntries':self._extent,'generation':generation})
            output=result['output'];entries=result['entries']
            if not shape(CONTRACT['actualOriginalOutputShape'],output) or not isinstance(entries,dict) or type(entries.get("size")) is not int or entries["size"]>self._extent:raise ValueError('incremental source output or cache extent mismatch')
            # Only commit a successful native pure computation. Returned
            # application values cannot mutate internal owned memo records.
            retained,used=trim_cache(entries,self._max_bytes)
            self._entries=copy.deepcopy(retained);self._generation=generation
            return {'output':copy.deepcopy(output),'cacheHits':result['cacheHits'],'cacheMisses':result['cacheMisses'],'priorInputCacheHits':result['priorInputCacheHits'],'retainedEntries':self._entries['size'],'retainedCacheWireBytes':used,'sessionGeneration':generation}
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--max-entries',type=int,required=True);parser.add_argument('--max-cache-bytes',type=int,required=True);args=parser.parse_args();session=IncrementalSession(args.max_entries,args.max_cache_bytes)
    for line in sys.stdin:
        try:result=session.update(json.loads(line,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('finite source JSON required'))));print(json.dumps(result,ensure_ascii=False,allow_nan=False),flush=True)
        except Exception as error:print(json.dumps({'error':str(error),'cacheUnchanged':True}),flush=True)
if __name__=='__main__':main()
