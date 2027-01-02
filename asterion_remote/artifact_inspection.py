"""Read-only, exact-digest structural artifact intake. Not a decompiler.

An authorized regular file is read through a bounded descriptor, checked
against the caller's exact identity, and parsed without execution or
extraction. Only declared binary interface names and bounded structural
metadata are returned; no raw bytes, arbitrary strings or code are exported.
"""
import hashlib
import hmac
import os
import stat
import struct
import json
import subprocess
import sys
from pathlib import Path

MAX_BYTES=64*1024*1024
MAX_SECTIONS=96
MAX_INTERFACES=256
MAX_NAME_BYTES=256
MAX_TABLE_ROWS=4096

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
        characteristics=struct.unpack_from("<I",table,i*40+36)[0]
        sections.append({"index":i,"virtual_address":va,"virtual_bytes":vsize,"file_offset":rawptr,"file_bytes":rawsize,
                         "characteristics":characteristics})
    return "PE",{"machine":machine,"bits":64 if magic==0x20b else 32,"flags":flags,"endianness":"little","entry_rva":struct.unpack_from("<I",opt,16)[0] if len(opt)>=20 else None},sections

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
        _,section_type,section_flags,address,offset,size,link,_,_,entry_size=row
        if section_type not in (0,8) and size:_check_span(data,offset,size)
        sections.append({"index":i,"type":section_type,"flags":section_flags,"virtual_address":address,"file_offset":offset,"logical_bytes":size,"file_bytes":0 if section_type in (0,8) else size,"link":link,"entry_size":entry_size})
    return "ELF",{"machine":machine,"bits":64 if is64 else 32,"type":kind,"entry":entry,"flags":flags,"segments":phnum,"endianness":"little" if ident[5]==1 else "big","os_abi":ident[7],"abi_version":ident[8]},sections

def _declared_name(data,offset,limit):
    if offset<0 or limit>len(data) or offset>=limit:
        raise ValueError("interface_name_outside_table")
    end=data.find(b"\0",offset,min(limit,offset+MAX_NAME_BYTES+1))
    if end<0:raise ValueError("interface_name_unterminated_or_too_long")
    raw=data[offset:end]
    if not raw or any(x<32 or x>126 for x in raw):
        raise ValueError("unsupported_interface_name_encoding")
    return raw.decode("ascii")

def _interface_result():
    return {"state":"declared_tables","dependencies":[],"imports":[],"exports":[],
            "truncated":False,"coverage":"declared_binary_interfaces_only"}

def _append(out,key,value):
    if len(out[key])>=MAX_INTERFACES:
        out["truncated"]=True
        return False
    out[key].append(value)
    return True

def _pe_interfaces(data,header,sections):
    out=_interface_result()
    pe=struct.unpack_from("<I",data,60)[0]
    size=struct.unpack_from("<H",data,pe+20)[0]
    opt=_span(data,pe+24,size)
    wide=header["bits"]==64
    directory=112 if wide else 96
    if len(opt)<directory:
        out["state"]="data_directories_unavailable"
        return out
    count=struct.unpack_from("<I",opt,directory-4)[0]
    if count==0:return out
    if count>(len(opt)-directory)//8:raise ValueError("invalid_pe_directory_count")
    # Delay-loaded imports are distinct from the ordinary import table.
    # Record their presence without claiming to have decoded them.
    out["delay_imports_present"]=count>13 and any(struct.unpack_from("<II",opt,directory+8*13))
    headers_size=struct.unpack_from("<I",opt,60)[0]
    def mapped(rva,length):
        matches=[]
        if headers_size and rva>=0 and rva+length<=min(headers_size,len(data)):
            matches.append((rva,min(headers_size,len(data))))
        for section in sections:
            delta=rva-section["virtual_address"]
            if delta>=0 and delta+length<=section["file_bytes"]:
                pos=section["file_offset"]+delta
                matches.append((pos,section["file_offset"]+section["file_bytes"]))
        if len(matches)!=1:raise ValueError("unmapped_or_ambiguous_pe_rva")
        return matches[0]
    def read(rva,fmt):
        pos,_=mapped(rva,struct.calcsize(fmt))
        return struct.unpack_from(fmt,data,pos)
    def name(rva,skip=0):
        pos,limit=mapped(rva,skip+1)
        return _declared_name(data,pos+skip,limit)
    def table(index):
        if index>=count:return (0,0)
        rva,length=struct.unpack_from("<II",opt,directory+8*index)
        if bool(rva)!=bool(length):raise ValueError("inconsistent_pe_directory")
        if length:mapped(rva,length)
        return rva,length
    # Public export table. Exported names and ordinals are actual entries,
    # not guessed function signatures or decompiled implementation.
    rva,length=table(0)
    if length:
        if length<40:raise ValueError("short_pe_export_directory")
        _,_,_,_,module_name,base,nfunctions,nnames,functions,names,ordinals=read(rva,"<IIHHIIIIIII")
        if module_name:out["declared_module_name"]=name(module_name)
        # Multiple named aliases can legitimately share one export ordinal.
        # Validate each name ordinal individually rather than mistaking alias
        # count for the number of distinct function addresses.
        if nfunctions:
            mapped(functions,4*nfunctions)
        if nnames:
            mapped(names,4*nnames);mapped(ordinals,2*nnames)
        named=set();named_rows=0
        for i in range(min(nnames,MAX_TABLE_ROWS)):
            nrva,=read(names+4*i,"<I")
            ordinal,=read(ordinals+2*i,"<H")
            if ordinal>=nfunctions:raise ValueError("invalid_pe_export_ordinal")
            address,=read(functions+4*ordinal,"<I")
            row={"name":name(nrva),"ordinal":base+ordinal,"rva":address}
            if rva<=address<rva+length:row["forwarded_to"]=name(address)
            if not _append(out,"exports",row):break
            named.add(ordinal);named_rows+=1
        if nnames>MAX_TABLE_ROWS or nfunctions>MAX_TABLE_ROWS:out["truncated"]=True
        # Do not falsely classify unseen named entries as ordinal-only.
        if named_rows==nnames:
            for ordinal in range(min(nfunctions,MAX_TABLE_ROWS)):
                if ordinal in named:continue
                address,=read(functions+4*ordinal,"<I")
                if not address:continue
                row={"ordinal":base+ordinal,"rva":address}
                if rva<=address<rva+length:row["forwarded_to"]=name(address)
                if not _append(out,"exports",row):break
    rva,length=table(1)
    if length:
        if length<20:raise ValueError("short_pe_import_directory")
        terminated=False
        step=8 if wide else 4
        fmt="<Q" if wide else "<I"
        ordinal_bit=1<<(step*8-1)
        limit=min(length//20,MAX_TABLE_ROWS)
        for i in range(limit):
            original,stamp,chain,dll,first=read(rva+20*i,"<IIIII")
            if not any((original,stamp,chain,dll,first)):
                terminated=True;break
            if not dll or not first:raise ValueError("invalid_pe_import_descriptor")
            module=name(dll)
            if not _append(out,"dependencies",module):break
            thunk=original or first
            thunk_end=False
            for j in range(MAX_TABLE_ROWS):
                value,=read(thunk+j*step,fmt)
                if not value:thunk_end=True;break
                item={"module":module}
                if value&ordinal_bit:item["ordinal"]=value&0xffff
                else:
                    if value>0xffffffff:raise ValueError("unresolved_pe_bound_import")
                    item["name"]=name(value,2)
                if not _append(out,"imports",item):break
            if not thunk_end:
                if out["truncated"]:break
                out["truncated"]=True;break
        if not terminated and not out["truncated"]:
            if length//20>MAX_TABLE_ROWS:out["truncated"]=True
            else:raise ValueError("unterminated_pe_import_directory")
    return out

def _elf_interfaces(data,header,sections):
    out=_interface_result()
    if not sections:
        out["state"]="section_tables_unavailable"
        return out
    out["dynamic_symbol_table_present"]=any(sec["type"]==11 for sec in sections)
    out["dynamic_table_present"]=any(sec["type"]==6 for sec in sections)
    out["symbol_versions_present"]=any(sec["type"] in (0x6ffffffd,0x6ffffffe,0x6fffffff) for sec in sections)
    order="<" if data[5]==1 else ">"
    wide=header["bits"]==64
    def names(section):
        index=section["link"]
        if not 0<=index<len(sections) or sections[index]["type"]!=3:
            raise ValueError("invalid_elf_string_table_link")
        strings=sections[index]
        start=strings["file_offset"];end=start+strings["file_bytes"]
        def get(offset):
            if offset<0 or start+offset>=end:raise ValueError("invalid_elf_name_offset")
            return _declared_name(data,start+offset,end)
        return get
    # Read bounded SHT_DYNAMIC and SHT_DYNSYM tables, never relocations,
    # arbitrary strings, or instruction bodies.
    for sec in sections:
        typ=sec["type"]
        if typ not in (6,11):continue
        fmt=order+(("qQ" if wide else "iI") if typ==6 else ("IBBHQQ" if wide else "IIIBBH"))
        record=struct.calcsize(fmt);step=sec["entry_size"]
        if step<record or sec["file_bytes"]%step:raise ValueError("invalid_elf_interface_entry_size")
        count=sec["file_bytes"]//step
        if count>MAX_TABLE_ROWS:out["truncated"]=True
        string=names(sec)
        for i in range(min(count,MAX_TABLE_ROWS)):
            row=struct.unpack_from(fmt,data,sec["file_offset"]+i*step)
            if typ==6:
                tag,value=row
                if tag==0:break
                if tag==1 and not _append(out,"dependencies",string(value)):break
                if tag==14:
                    soname=string(value)
                    if "soname" in out and out["soname"]!=soname:raise ValueError("conflicting_elf_soname")
                    out["soname"]=soname
                if tag in (0x6ffffff0,0x6ffffffc,0x6ffffffe):out["symbol_versions_present"]=True
            else:
                if wide:index,info,other,shndx,value,size=row
                else:index,value,size,info,other,shndx=row
                binding=info>>4
                visibility=other&3
                if index==0 or binding not in (1,2) or visibility not in (0,3):continue
                if shndx>=len(sections) and shndx<0xff00:raise ValueError("invalid_elf_symbol_section")
                item={"name":string(index),"binding":"global" if binding==1 else "weak","type":info&15}
                if shndx:item.update(value=value,size=size,section=shndx)
                if not _append(out,"exports" if shndx else "imports",item):break
    return out

def _interfaces(data,kind,header,sections):
    if kind not in ("PE","ELF"):return {"state":"unsupported_format","coverage":"none"}
    try:
        return _pe_interfaces(data,header,sections) if kind=="PE" else _elf_interfaces(data,header,sections)
    except (ValueError,struct.error) as error:
        # Never publish a partial table as a complete interface. Keep the
        # independently verified identity and structural intake available.
        return {"state":"unavailable","coverage":"none","reason":str(error)[:120]}

def _exact_open_path(file,path):
    # The descriptor must resolve to the original canonical selected file,
    # even if a directory is replaced between the allowed-root check and open.
    expected=os.path.normcase(os.path.abspath(path))
    if os.name=="nt":
        import ctypes,msvcrt
        from ctypes import wintypes
        kernel=ctypes.WinDLL("kernel32",use_last_error=True)
        final=kernel.GetFinalPathNameByHandleW
        final.argtypes=[wintypes.HANDLE,wintypes.LPWSTR,wintypes.DWORD,wintypes.DWORD]
        final.restype=wintypes.DWORD
        extent=final(msvcrt.get_osfhandle(file.fileno()),None,0,0)
        if not 0<extent<=32768:raise ValueError("artifact_open_identity_unavailable")
        buffer=ctypes.create_unicode_buffer(extent+1)
        if not 0<final(msvcrt.get_osfhandle(file.fileno()),buffer,len(buffer),0)<len(buffer):
            raise ValueError("artifact_open_identity_unavailable")
        def ordinary_name(value):
            if value.startswith('\\\\?\\UNC\\'):value='\\\\'+value[8:]
            elif value.startswith('\\\\?\\'):value=value[4:]
            return os.path.normcase(os.path.normpath(value))
        if ordinary_name(buffer.value)!=ordinary_name(expected):raise ValueError("artifact_open_path_changed")
    elif sys.platform.startswith("linux"):
        actual=os.readlink("/proc/self/fd/"+str(file.fileno()))
        if os.path.normcase(os.path.normpath(actual))!=expected:raise ValueError("artifact_open_path_changed")


def _verified_bytes(path:Path,expected_sha256:str|None):
    path=Path(os.path.abspath(path))
    before=path.lstat()
    def ordinary(info):
        return stat.S_ISREG(info.st_mode) and not getattr(info,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0x400)
    if not ordinary(before) or not 1<=before.st_size<=MAX_BYTES:
        raise ValueError("regular_file_size_budget")
    with path.open("rb") as file:
        opened=os.fstat(file.fileno())
        identity=lambda s:(s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
        if identity(opened)!=identity(before):raise ValueError("artifact_changed")
        _exact_open_path(file,path)
        data=file.read(MAX_BYTES+1)
        if len(data)!=opened.st_size or identity(os.fstat(file.fileno()))!=identity(opened):raise ValueError("artifact_changed")
        _exact_open_path(file,path)
    after=path.lstat()
    if not ordinary(after) or identity(after)!=identity(before):raise ValueError("artifact_changed")
    digest=hashlib.sha256(data).hexdigest()
    if expected_sha256 is not None and not hmac.compare_digest(digest,expected_sha256):raise ValueError("artifact_digest_mismatch")
    return data,digest

def inspect(path:Path,expected_sha256:str):
    data,digest=_verified_bytes(path,expected_sha256)
    return _inspect_bytes(data,digest)

def _inspect_bytes(data,digest):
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
            "interfaces":_interfaces(data,kind,header,rows),
            "coverage":"static_header_section_and_declared_interface_intake","target_executed":False,"source_recovered":False,
            "limitations":["Declared PE/ELF tables only; absent or malformed tables are not inferred.",
                           "No disassembly, decompilation, behavioral reconstruction or compatibility certification."]}


MAX_DECODE_BYTES=16384
MAX_DECODE_INSTRUCTIONS=2048


def disassemble(path:Path,expected_sha256:str,section:int,offset:int,length:int):
    """Disassemble an exact, bounded file-backed executable window.

    A separate local decoder process receives only the verified selected
    bytes. It never loads, executes, or dynamically links the artifact.
    This is linear static decoding, not control-flow recovery or decompilation.
    """
    if any(type(x) is not int for x in (section,offset,length)) or not (
            0<=section<MAX_SECTIONS and 0<=offset<=MAX_BYTES and 1<=length<=MAX_DECODE_BYTES):
        raise ValueError("invalid_decode_window")
    data,digest=_verified_bytes(path,expected_sha256)
    if data.startswith(b"MZ"):
        kind,header,sections=_pe(data)
        machine=header["machine"]
        arch={(0x14c,32):"x86",(0x8664,64):"x86_64",(0xaa64,64):"aarch64"}.get((machine,header["bits"]))
        endian="little";address_kind="pe_rva"
    elif data.startswith(b"\x7fELF"):
        kind,header,sections=_elf(data)
        machine=header["machine"]
        arch={(3,32):"x86",(62,64):"x86_64",(183,64):"aarch64"}.get((machine,header["bits"]))
        endian="little" if data[5]==1 else "big";address_kind="elf_virtual_address"
    else:raise ValueError("unsupported_decode_format")
    if arch is None or (arch.startswith("x86") and endian!="little"):
        raise ValueError("unsupported_or_ambiguous_instruction_architecture")
    if section>=len(sections):raise ValueError("unknown_section")
    row=sections[section]
    executable=bool(row["characteristics"]&0x20000000) if kind=="PE" else bool(row["flags"]&4)
    if not executable:raise ValueError("section_not_declared_executable")
    available=row["file_bytes"]
    if kind=="PE" and row["virtual_bytes"]:
        available=min(available,row["virtual_bytes"])
    if offset+length>available:raise ValueError("decode_window_outside_executable_file_bytes")
    address=row["virtual_address"]+offset
    if address+length>=1<<header["bits"]:raise ValueError("decode_address_overflow")
    if arch=="aarch64" and (address%4 or length%4):raise ValueError("unaligned_aarch64_window")
    raw=_span(data,row["file_offset"]+offset,length)
    window_sha=hashlib.sha256(raw).hexdigest()
    request={"architecture":arch,"endian":endian,"address":address,
             "bytes":raw.hex(),"max_instructions":MAX_DECODE_INSTRUCTIONS}
    # Avoid passing host bearer/approval tokens to the native decoder.
    env={k:v for k,v in os.environ.items() if k.upper() in
         {"SYSTEMROOT","WINDIR","SYSTEMDRIVE","TEMP","TMP","PATH","LANG","LC_ALL"}}
    try:
        process=subprocess.run([sys.executable,"-I",str(Path(__file__).with_name("artifact_decode_worker.py"))],
            input=json.dumps(request,separators=(",",":")).encode("ascii"),
            stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=10,env=env,check=False)
    except subprocess.TimeoutExpired as exc:raise ValueError("decoder_timeout") from exc
    except OSError as exc:raise ValueError("decoder_unavailable") from exc
    if process.returncode or len(process.stdout)>1024*1024:
        raise ValueError("decoder_failed")
    try:decoded=json.loads(process.stdout)
    except (ValueError,UnicodeError) as exc:raise ValueError("invalid_decoder_receipt") from exc
    if decoded.get("error"):raise ValueError(str(decoded["error"])[:100])
    if not isinstance(decoded.get("instructions"),list) or len(decoded["instructions"])>MAX_DECODE_INSTRUCTIONS:
        raise ValueError("invalid_decoder_receipt")
    # Verify a contiguous prefix of the same requested window, independently
    # of the decoder's reported completion and coverage fields.
    consumed=0
    for instruction in decoded["instructions"]:
        size=instruction.get("size")
        if type(size) is not int or not 1<=size<=16 or consumed+size>length or instruction.get("address")!=address+consumed:
            raise ValueError("invalid_instruction_extent")
        if not isinstance(instruction.get("mnemonic"),str) or not isinstance(instruction.get("operands"),str):
            raise ValueError("invalid_instruction_record")
        consumed+=size
    report={"ok":True,"sha256":digest,"format":kind,"architecture":arch,
            "address_kind":address_kind,"section":section,"offset":offset,"requested_bytes":length,
            "window_sha256":window_sha,"decoded_bytes":consumed,"instructions":decoded["instructions"],
            "decoder":decoded.get("decoder"),"decoder_version":decoded.get("version"),
            "coverage":"bounded_linear_static_decode","complete_window":consumed==length,
            "target_executed":False,"source_recovered":False,"control_flow_recovered":False}
    report["receipt_sha256"]=hashlib.sha256(json.dumps(report,sort_keys=True,separators=(",",":")).encode()).hexdigest()
    return report

def control_flow(path:Path,expected_sha256:str,section:int,offset:int,length:int,entry_addresses=None):
    """Actual exact decode followed by bounded reachable static CFG."""
    from .artifact_control_flow import recover
    decoded=disassemble(path,expected_sha256,section,offset,length)
    return recover(decoded,entry_addresses)

def compatibility(left_path:Path,left_sha256:str,right_path:Path,right_sha256:str):
    """Exact source-free two-artifact declared interface comparison."""
    from .artifact_control_flow import compare_declared_interfaces
    return compare_declared_interfaces(inspect(left_path,left_sha256),inspect(right_path,right_sha256))
