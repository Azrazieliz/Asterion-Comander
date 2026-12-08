"""Read-only, exact-digest structural artifact intake. Not a decompiler.

An authorized regular file is read through a bounded descriptor, checked
against the caller's exact identity, and parsed without execution or
extraction. No content strings or raw bytes are exported.
"""
import hashlib
import hmac
import os
import stat
import struct
from pathlib import Path

MAX_BYTES=64*1024*1024
MAX_SECTIONS=96

def _check_span(data,offset,length):
    if offset<0 or length<0 or offset>len(data) or length>len(data)-offset:
        raise ValueError("structure_outside_artifact")

def _span(data,offset,length):
    _check_span(data,offset,length)
    return data[offset:offset+length]

def _pe(data):
    offset=struct.unpack_from("<I",_span(data,0,64),60)[0]
    coff=_span(data,offset,24)
    if coff[:4]!=b"PE\0\0":raise ValueError("invalid_pe_signature")
    machine,count,_,_,_,optional,flags=struct.unpack_from("<HHIIIHH",coff,4)
    if count>MAX_SECTIONS or optional>4096:raise ValueError("section_budget_exceeded")
    opt=_span(data,offset+24,optional)
    if len(opt)<2:raise ValueError("missing_optional_header")
    magic=struct.unpack_from("<H",opt)[0]
    if magic not in (0x10b,0x20b):raise ValueError("unsupported_pe_format")
    table=_span(data,offset+24+optional,count*40)
    sections=[]
    for i in range(count):
        vsize,va,rawsize,rawptr=struct.unpack_from("<IIII",table,i*40+8)
        if rawsize:_check_span(data,rawptr,rawsize)
        sections.append({"index":i,"virtual_address":va,"virtual_bytes":vsize,"file_offset":rawptr,"file_bytes":rawsize})
    return "PE",{"machine":machine,"bits":64 if magic==0x20b else 32,"flags":flags},sections

def _elf(data):
    ident=_span(data,0,16)
    if ident[4] not in (1,2) or ident[5] not in (1,2):raise ValueError("unsupported_elf_encoding")
    order="<" if ident[5]==1 else ">"
    is64=ident[4]==2
    fmt=order+("HHIQQQIHHHHHH" if is64 else "HHIIIIIHHHHHH")
    values=struct.unpack(fmt,_span(data,16,struct.calcsize(fmt)))
    kind,machine,_,entry,phoff,shoff,flags,ehsize,phsize,phnum,shsize,shnum,_=values
    if shnum>MAX_SECTIONS or phnum>MAX_SECTIONS:raise ValueError("section_budget_exceeded")
    if shnum:
        expected=64 if is64 else 40
        if shsize<expected:raise ValueError("invalid_elf_section_size")
        _span(data,shoff,shsize*shnum)
    if phnum:
        if phsize<(56 if is64 else 32):raise ValueError("invalid_elf_segment_size")
        _span(data,phoff,phsize*phnum)
    sections=[]
    for i in range(shnum):
        fmt=order+("IIQQQQIIQQ" if is64 else "IIIIIIIIII")
        row=struct.unpack(fmt,_span(data,shoff+i*shsize,struct.calcsize(fmt)))
        _,section_type,section_flags,address,offset,size,*_=row
        if section_type not in (0,8) and size:_check_span(data,offset,size)
        sections.append({"index":i,"type":section_type,"flags":section_flags,"virtual_address":address,"file_offset":offset,"logical_bytes":size,"file_bytes":0 if section_type in (0,8) else size})
    return "ELF",{"machine":machine,"bits":64 if is64 else 32,"type":kind,"entry":entry,"flags":flags,"segments":phnum},sections

def inspect(path:Path,expected_sha256:str):
    path=Path(path)
    if path.is_symlink():raise ValueError("symbolic_link_not_admitted")
    before=path.stat()
    if not stat.S_ISREG(before.st_mode) or not 1<=before.st_size<=MAX_BYTES:
        raise ValueError("regular_file_size_budget")
    with path.open("rb") as file:
        opened=os.fstat(file.fileno())
        identity=lambda s:(s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
        if identity(opened)!=identity(before):raise ValueError("artifact_changed")
        data=file.read(MAX_BYTES+1)
        if len(data)!=opened.st_size or identity(os.fstat(file.fileno()))!=identity(opened):
            raise ValueError("artifact_changed")
    if identity(path.stat())!=identity(before):raise ValueError("artifact_changed")
    digest=hashlib.sha256(data).hexdigest()
    if not hmac.compare_digest(digest,expected_sha256):raise ValueError("artifact_digest_mismatch")
    if data.startswith(b"MZ"):kind,header,rows=_pe(data)
    elif data.startswith(b"\x7fELF"):kind,header,rows=_elf(data)
    elif data.startswith((b"PK\x03\x04",b"PK\x05\x06")):
        kind,header,rows="ZIP container",{},[]
        # Only the bounded end-of-central-directory record. No archive extraction.
        end=data.rfind(b"PK\x05\x06",max(0,len(data)-65557))
        if end<0:raise ValueError("zip_directory_missing")
        _,disk,cd_disk,n_disk,n_total,cd_size,cd_offset,comment=struct.unpack("<4sHHHHIIH",_span(data,end,22))
        if disk or cd_disk or n_disk!=n_total or n_total==65535 or cd_size==0xffffffff or cd_offset==0xffffffff:
            raise ValueError("unsupported_multidisk_or_zip64")
        if end+22+comment!=len(data) or cd_offset+cd_size>end:raise ValueError("invalid_zip_directory")
        header={"declared_entries":n_total,"directory_offset":cd_offset,"directory_bytes":cd_size}
    else:kind,header,rows="Unknown format",{},[]
    return {"ok":True,"sha256":digest,"size":len(data),"format":kind,"header":header,"structures":rows,
            "coverage":"static_header_and_section_intake","target_executed":False,"source_recovered":False,
            "limitations":["No disassembly, decompilation, behavioral reconstruction or compatibility certification."]}
