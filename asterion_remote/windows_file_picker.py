"""Read-only, paged file selection inside the existing Windows root authority.

This is a contextual transfer picker, not another storage provider or command
surface. Transfer admission still independently verifies the selected source or
destination. Directory cursors carry only lexical enumeration position.
"""
from __future__ import annotations

import heapq
import json
import os
import stat
from pathlib import Path
from typing import Literal

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

PAGE_SIZE=32
PAGE_BYTES=180*1024 # comfortably below both existing 256 KiB receipt fences
MAX_PATH=2048


class Cursor(BaseModel):
    model_config=ConfigDict(extra="forbid")
    name:str=Field(min_length=1,max_length=MAX_PATH)
    directory:bool=Field(strict=True)


class PickerRequest(BaseModel):
    model_config=ConfigDict(extra="forbid")
    path:str|None=Field(default=None,min_length=1,max_length=MAX_PATH)
    after:Cursor|None=None
    mode:Literal["files","directories"]="files"


def _order(name,directory):
    return not directory,name.casefold(),name


def _safe_info(entry):
    info=entry.stat(follow_symlinks=False)
    if (stat.S_ISLNK(info.st_mode) or
        getattr(info,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0x400)):
        return None
    if not (stat.S_ISDIR(info.st_mode) or stat.S_ISREG(info.st_mode)):return None
    return info


def _row(path,name,info,relative):
    value=relative(path)
    if not isinstance(value,str) or not 1<=len(value)<=MAX_PATH:return None
    try:value.encode("utf-8");name.encode("utf-8")
    except UnicodeError:return None
    directory=stat.S_ISDIR(info.st_mode)
    if not directory and not 0<=info.st_size<=(1<<53)-1:return None
    return {"name":name,"path":value,"directory":directory,
            "size":None if directory else info.st_size}


def _page(items,path,parent,after=None,unavailable=0):
    output=[]
    remaining=len(items)>PAGE_SIZE
    for row in items[:PAGE_SIZE]:
        trial={"path":path,"parent":parent,"items":output+[row],
               "next":{"name":row["name"],"directory":row["directory"]},"unavailable_count":unavailable}
        if len(json.dumps(trial,ensure_ascii=False).encode("utf-8"))>PAGE_BYTES:
            remaining=True
            break
        output.append(row)
    if remaining and not output:raise HTTPException(422,"Windows file picker entry exceeds receipt extent")
    cursor=({"name":output[-1]["name"],"directory":output[-1]["directory"]} if remaining else None)
    return {"path":path,"parent":parent,"items":output,"next":cursor,"unavailable_count":unavailable}


def browse(data:PickerRequest,safe_path,relative,roots:list[Path]):
    if data.path is None:
        rows=[];seen=set()
        threshold=_order(data.after.name,data.after.directory) if data.after else None
        for root in roots:
            try:
                path=safe_path(str(root))
                if path in seen:continue
                info=path.stat()
                if not stat.S_ISDIR(info.st_mode):continue
                name=relative(path)
                row=_row(path,name,info,relative)
                if row is not None and (threshold is None or _order(name,True)>threshold):
                    rows.append(row);seen.add(path)
            except (OSError,ValueError,HTTPException):continue
        # Roots are the configured authority inventory, not arbitrary drives.
        rows.sort(key=lambda row:_order(row["name"],True))
        return _page(rows,None,None)
    try:directory=safe_path(data.path)
    except PermissionError as exc:raise HTTPException(403,"Windows directory outside configured roots") from exc
    if not directory.is_dir():raise HTTPException(404,"Windows directory unavailable")
    path=relative(directory)
    parent=None
    try:
        # Parent navigation ends exactly at the configured authority root.
        if directory not in roots:
            previous=safe_path(str(directory.parent))
            if previous!=directory:parent=relative(previous)
    except (OSError,ValueError,HTTPException,PermissionError):pass
    threshold=_order(data.after.name,data.after.directory) if data.after else None
    unavailable=0
    def candidates():
        nonlocal unavailable
        with os.scandir(directory) as entries:
            for entry in entries:
                try:
                    info=_safe_info(entry)
                    if info is None:continue
                    is_dir=stat.S_ISDIR(info.st_mode)
                    if data.mode=="directories" and not is_dir:continue
                    key=_order(entry.name,is_dir)
                    if threshold is not None and key<=threshold:continue
                    resolved=safe_path(entry.path)
                    # No path substitution: a symlink/junction or concurrent
                    # resolver change must not expose another root or target.
                    if resolved!=directory/entry.name:continue
                    row=_row(resolved,entry.name,info,relative)
                    if row is None:unavailable+=1;continue
                    yield key,row
                except (OSError,ValueError,HTTPException,PermissionError):
                    unavailable+=1
    try:
        selected=heapq.nsmallest(PAGE_SIZE+1,candidates(),key=lambda item:item[0])
    except PermissionError as exc:raise HTTPException(403,"Windows directory access denied") from exc
    except OSError as exc:raise HTTPException(503,"Windows directory unavailable") from exc
    return _page([row for _,row in selected],path,parent,data.after,unavailable)
