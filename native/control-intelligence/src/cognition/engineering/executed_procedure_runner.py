"""Private fixed-ABI source procedure runner, intended for isolated offline worker."""
import importlib, json, pathlib, re, sys

def main():
    if len(sys.argv)!=5:raise ValueError('fixed source procedure invocation required')
    directory,module,symbol,mode=sys.argv[1:];root=pathlib.Path(directory).resolve();project=pathlib.Path(__file__).resolve().parent
    if project not in root.parents or not root.is_dir():raise ValueError('source procedure root escaped')
    if not all(re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*',part) for part in module.split('.')) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*',symbol):raise ValueError('invalid fixed source callable')
    sys.path.insert(0,str(root));entry=importlib.import_module(module);origin=pathlib.Path(entry.__file__).resolve()
    if root not in origin.parents:raise ValueError('imported a different source procedure')
    fn=getattr(entry,symbol);payload=json.load(sys.stdin)
    if mode=='record':result=fn(payload)
    elif mode=='named-fields':result=fn(**payload)
    else:raise ValueError('unreviewed callable ABI')
    print(json.dumps(result,ensure_ascii=False,allow_nan=False))
if __name__=='__main__':main()
