"""Private fixed-function subprocess for static instruction decoding."""
import json
import sys
import os
import re
import tempfile
import subprocess


def trusted_gnu_raw_decode(request,data):
    # Existing system-disassembler fallback, no caller-supplied executable,
    # no dynamic artifact loading and no original binary path.
    binary="/usr/bin/objdump"
    arch={"x86":"i386","x86_64":"i386:x86-64"}.get(request["architecture"])
    if arch is None or request["endian"]!="little" or not os.path.isfile(binary):
        return {"error":"capstone_decoder_not_installed"}
    with tempfile.TemporaryDirectory(prefix="control-decode-") as directory:
        path=os.path.join(directory,"exact-window.bin")
        with open(path,"wb") as stream:stream.write(data)
        proc=subprocess.run([binary,"-D","-b","binary","-m",arch,"--adjust-vma="+hex(request["address"]),"-M","intel","--insn-width=16",path],
            stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=6,check=False,env={"LANG":"C","LC_ALL":"C","PATH":"/usr/bin:/bin"})
        if proc.returncode or len(proc.stdout)>1024*1024:return {"error":"trusted_decoder_failed"}
        result=[];at=request["address"]
        for line in proc.stdout.decode("ascii",errors="strict").splitlines():
            match=re.fullmatch(r"\s*([0-9a-f]+):\t([0-9a-f ]+)\t([^\s]+)(?:\s+(.*))?",line)
            if match is None:continue
            address=int(match[1],16);instruction_bytes=bytes.fromhex(match[2]);mnemonic=match[3]
            if address!=at or not instruction_bytes or mnemonic in (".byte","(bad)") or instruction_bytes!=data[at-request["address"]:at-request["address"]+len(instruction_bytes)]:break
            result.append({"address":address,"size":len(instruction_bytes),"mnemonic":mnemonic,"operands":match[4] or ""})
            at+=len(instruction_bytes)
            if len(result)>=request["max_instructions"]:break
        return {"decoder":"GNU objdump (trusted raw-byte fallback)","version":"system","instructions":result}

def main():
    request=json.loads(sys.stdin.buffer.read(40000))
    if set(request)!={"architecture","endian","address","bytes","max_instructions"}:
        raise ValueError("invalid request")
    data=bytes.fromhex(request["bytes"])
    count=request["max_instructions"];address=request["address"]
    if not 1<=len(data)<=16384 or type(count) is not int or not 1<=count<=2048 or type(address) is not int or address<0:
        raise ValueError("invalid limits")
    try:import capstone
    except ImportError:
        print(json.dumps(trusted_gnu_raw_decode(request,data)));return
    modes={"x86":(capstone.CS_ARCH_X86,capstone.CS_MODE_32),
           "x86_64":(capstone.CS_ARCH_X86,capstone.CS_MODE_64),
           "aarch64":(capstone.CS_ARCH_ARM64,capstone.CS_MODE_ARM)}
    arch,mode=modes[request["architecture"]]
    if request["endian"]=="big":mode|=capstone.CS_MODE_BIG_ENDIAN
    elif request["endian"]!="little":raise ValueError("invalid byte order")
    decoder=capstone.Cs(arch,mode)
    decoder.detail=False
    decoder.skipdata=False
    result=[{"address":a,"size":size,"mnemonic":mnemonic,"operands":operands}
            for a,size,mnemonic,operands in decoder.disasm_lite(data,address,count)]
    print(json.dumps({"decoder":"Capstone","version":capstone.__version__,"instructions":result},
                     ensure_ascii=True,separators=(",",":")))


if __name__=="__main__":
    main()
