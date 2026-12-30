"""Measure build-host resources for Control's growing native source.

Sizing is a compiler scheduling policy, not an intelligence or runtime limit.
Chosen units and workers can be overridden with an explicit compiler profile.
No system memory changes, network calls, or compilation are performed here.
"""
from pathlib import Path
import math
import os
import platform

_MIB = 1024 ** 2
_GIB = 1024 ** 3

def available_memory():
    candidates = []
    try:
        for line in Path("/proc/meminfo").read_text().splitlines():
            if line.startswith("MemAvailable:"):
                candidates.append(int(line.split()[1]) * 1024)
                break
    except (OSError, ValueError, IndexError):
        pass
    for limit_path, current_path in (
        ("/sys/fs/cgroup/memory.max", "/sys/fs/cgroup/memory.current"),
        ("/sys/fs/cgroup/memory/memory.limit_in_bytes", "/sys/fs/cgroup/memory/memory.usage_in_bytes"),
    ):
        try:
            raw = Path(limit_path).read_text().strip()
            if raw != "max":
                limit = int(raw)
                if 0 < limit < (1 << 60):
                    candidates.append(max(0, limit - int(Path(current_path).read_text().strip())))
        except (OSError, ValueError):
            pass
    if platform.system() == "Windows":
        try:
            import ctypes
            class MemoryStatus(ctypes.Structure):
                _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong),
                            ("totalPhys", ctypes.c_ulonglong), ("availPhys", ctypes.c_ulonglong),
                            ("totalPageFile", ctypes.c_ulonglong), ("availPageFile", ctypes.c_ulonglong),
                            ("totalVirtual", ctypes.c_ulonglong), ("availVirtual", ctypes.c_ulonglong),
                            ("availExtendedVirtual", ctypes.c_ulonglong)]
            status = MemoryStatus()
            status.length = ctypes.sizeof(status)
            if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
                candidates.append(int(status.availPhys))
        except (AttributeError, OSError):
            pass
    if not candidates:
        try:
            pages = int(os.sysconf("SC_AVPHYS_PAGES"))
            size = int(os.sysconf("SC_PAGE_SIZE"))
            if pages > 0 and size > 0:
                candidates.append(pages * size)
        except (AttributeError, OSError, ValueError):
            pass
    return min(candidates) if candidates else None

def available_cpus():
    try:
        return sorted(os.sched_getaffinity(0))
    except AttributeError:
        return list(range(os.cpu_count() or 1))

def profile(source_root, memory_bytes=None, cpus=None, source_files=None):
    root = Path(source_root)
    cpus = available_cpus() if cpus is None else list(cpus)
    if not cpus:
        raise ValueError("No current compiler CPU allocation")
    roots = [root / "native" / "control-intelligence" / "src"]
    source_files = [f for p in roots for f in p.rglob("*.rs") if f.is_file()] if source_files is None else list(source_files)
    source_bytes = sum(f.stat().st_size for f in source_files)
    measured = available_memory() if memory_bytes is None else memory_bytes
    # Unknown memory is conservative rather than an invented measurement.
    working_memory = 4 * _GIB if measured is None else max(measured, 1)
    # Large generated schema/IR code puts pressure on a few big LLVM units.
    # Increase the partition count as source grows or available RAM shrinks.
    target_source_per_unit = max(96 * 1024, min(2 * _MIB, working_memory // 32768))
    estimated_units = max(8, math.ceil(source_bytes / target_source_per_unit))
    units = 1 << (estimated_units - 1).bit_length()
    workers = max(1, min(len(cpus), working_memory // (5 * _GIB)))
    return {
        "compilerWorkers": workers,
        "codegenUnits": units,
        "actualAvailableMemoryBytes": measured,
        "actualAvailableCpuCount": len(cpus),
        "actualOwnedRustSourceBytes": source_bytes,
        "actualOwnedRustSourceFileCount": len(source_files),
        "estimatedSourceBytesPerCodegenUnit": target_source_per_unit,
        "compilerSchedulingEstimateNotRuntimeCapabilityLimit": True,
    }


def owned_partition_profiles(source_root):
    root=Path(source_root)
    source=root/"native/control-intelligence/src"
    all_files=set(p for p in source.rglob("*.rs") if p.is_file())
    cognition=source/"cognition"
    engineering=set(p for directory in (cognition/"engineering",source/"reasoning",source/"evolution")
                    for p in directory.rglob("*.rs") if p.is_file())
    engineering.update(p for p in (cognition/"engineering.rs",cognition/"continuation.rs",
                                  cognition/"native_observation_criterion.rs",source/"reasoning.rs",
                                  source/"evolution.rs",source/"control_share_d3c77a5d43c9.rs") if p.is_file())
    semantic=set(cognition/"semantic"/(name+".rs") for name in
                 ("terms","reason","proof","delta_join","demand","base_index","meaning_graph"))
    semantic={p for p in semantic if p.is_file()}
    engineering.update((root/"native/control-engineering-core/src").rglob("*.rs"))
    semantic.update((root/"native/control-semantic-core/src").rglob("*.rs"))
    # Voice lives in the same canonical source tree but production codegen
    # now owns it in a separate rlib, so do not size the parent twice.
    voice=set((source/"voice").rglob("*.rs"))
    voice.update((root/"native/control-voice-core/src").rglob("*.rs"))
    # Explicit canonical ownership: files kept in the source tree are not
    # additionally compiled by the ordinary root.
    execution=set(p for directory in (cognition/"language",cognition/"planning",cognition/"binary_compatibility",cognition/"binary_reconstruction",cognition/"binary_flow")
                  for p in directory.rglob("*.rs") if p.is_file())
    execution.update(p for p in (cognition/(n+".rs") for n in ("language","planning","binary_compatibility","binary_objective","binary_flow","binary_goal_graph","binary_wasm","binary_reconstruction","upgrade_failure_revision","source_operator_corpus","contract_source","contract_schema","contract_schema_value","source_native_goal_role_relevance","source_operator_projections","source_revision_operator_projections")) if p.is_file())
    execution.update(p for p in (cognition/"semantic"/(n+".rs") for n in ("learning","causal","relational_induction","context_template","relational_context_identity","conditional_formula","rule_program","rule_raw_match","rule_query_results")) if p.is_file())
    execution.update((root/"native/control-cognitive-execution-core/src").rglob("*.rs"))
    engineering.update(p for p in (cognition/(n+".rs") for n in ("science","feature_learning","protocol_learning")) if p.is_file())
    engineering.update(p for p in cognition.glob("science_*.rs") if p.is_file())
    memory=available_memory()
    cpus=available_cpus()
    return {name:profile(root,memory,cpus,files) for name,files in (
        ("control-intelligence",all_files-engineering-semantic-voice-execution),
        ("control-cognitive-execution-core",execution),
        ("control-engineering-core",engineering),
        ("control-semantic-core",semantic),
        ("control-voice-core",voice))}
