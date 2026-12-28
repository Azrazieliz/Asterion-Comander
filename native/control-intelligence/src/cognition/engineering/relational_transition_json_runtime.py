"""Explicit original JSON persistence option with exact transaction semantics."""
import json
import os
import tempfile
from pathlib import Path
from interfaces import shape


def read_state(path, initial):
    target=Path(path)
    if not target.exists():
        return initial
    with target.open('r',encoding='utf-8') as stream:
        state=json.load(stream)
    if not shape(STATE_SHAPE,state):
        raise ValueError('Stored original relational state interface is invalid')
    return state


def step(path,data,run,state_field):
    if not path or state_field!='state':
        raise ValueError('Explicit JSON application state path required')
    lock=path+'.asterion.lock'
    fd=os.open(lock,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600)
    os.close(fd)
    temporary=None
    try:
        previous=read_state(path,data.get(state_field))
        if not shape(STATE_SHAPE,previous):
            raise ValueError('Explicit typed initial state required')
        request=dict(data); request[state_field]=previous
        result=run(request); current=result[state_field]
        if result['status']!='committed':
            if current!=previous:
                raise ValueError('Rejected or replayed source command attempted to change state')
            return result
        if current['revision']!=previous['revision']+1 or current['receipts'][:-1]!=previous['receipts']:
            raise ValueError('Generated command violated exact revision/receipt contract')
        with tempfile.NamedTemporaryFile(mode='w',encoding='utf-8',dir=Path(path).resolve().parent,delete=False) as out:
            temporary=out.name
            json.dump(current,out,ensure_ascii=False,allow_nan=False)
            out.flush();os.fsync(out.fileno())
        os.replace(temporary,path);temporary=None
        return result
    finally:
        if temporary is not None:
            try:os.unlink(temporary)
            except FileNotFoundError:pass
        os.unlink(lock)
