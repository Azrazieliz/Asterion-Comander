"""Private fixed-function subprocess for static instruction decoding."""
import json
import sys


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
        print(json.dumps({"error":"capstone_decoder_not_installed"}));return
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
