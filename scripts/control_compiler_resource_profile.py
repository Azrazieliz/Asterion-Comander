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
    competence_owned = ['autonomous_workflow_repair.rs', 'cross_project_learning.rs', 'cross_project_method.rs', 'cross_project_source_binding.rs', 'cross_project_source_survey.rs', 'discovery_strategy.rs', 'document_concept_induction.rs', 'document_relational_kernel.rs', 'document_role_topology.rs', 'executable_case_identity.rs', 'executable_experience.rs', 'executable_scope_learning.rs', 'experience_acquisition.rs', 'experience_acquisition/boundary_acquisition.rs', 'experience_kernel.rs', 'experience_role_transfer.rs', 'goal_acquired_role_transfer.rs', 'goal_behavioral_abstraction.rs', 'goal_behavioral_dependency_slice.rs', 'goal_behavioral_output_projection.rs', 'goal_behavioral_role_projection.rs', 'goal_behavioral_structural_roles.rs', 'goal_callable_abstraction.rs', 'goal_competence_acquisition.rs', 'goal_composite_harvest.rs', 'goal_composite_skill.rs', 'goal_compositional_native_graph.rs', 'goal_context_representation_donors.rs', 'goal_cross_capsule_computation.rs', 'goal_executable_scope_selection.rs', 'goal_graph_direct_search.rs', 'goal_graph_input_identity.rs', 'goal_graph_link_overlay.rs', 'goal_graph_operator.rs', 'goal_graph_optional_binding.rs', 'goal_graph_role_decomposition.rs', 'goal_higher_order_lift.rs', 'goal_historical_regression.rs', 'goal_inverse_lift.rs', 'goal_learning_cycle.rs', 'goal_learning_cycle/experience_principles.rs', 'goal_learning_cycle/experience_principles/concept_schema.rs', 'goal_learning_cycle/experience_principles/conditional_applicability.rs', 'goal_learning_cycle/experience_principles/contextual_delta.rs', 'goal_learning_cycle/experience_principles/crossmodal_role_topology.rs', 'goal_learning_cycle/experience_principles/informative_observations.rs', 'goal_learning_cycle/experience_principles/obligation_correspondence.rs', 'goal_learning_cycle/experience_principles/relational_composition.rs', 'goal_learning_cycle/experience_principles/source_relations.rs', 'goal_ordinary_partial_evolution.rs', 'goal_ordinary_program_evolution.rs', 'goal_predecessor_migration.rs', 'goal_prior_repair.rs', 'goal_program_abstraction.rs', 'goal_program_abstraction_frontier.rs', 'goal_program_interpolants.rs', 'goal_recursive_abstraction.rs', 'goal_relation_algebra_lift.rs', 'goal_relation_record_adapter.rs', 'goal_relational_application_contract.rs', 'goal_relational_composition.rs', 'goal_relational_donors.rs', 'goal_relational_fit_selection.rs', 'goal_relational_observed_interface.rs', 'goal_relational_recurrence.rs', 'goal_representation_transport.rs', 'goal_residual_evolution.rs', 'goal_source_discovery.rs', 'goal_transition_lift.rs', 'goal_transition_recurrence.rs', 'goal_workflow_adapter.rs', 'goal_workflow_discovery.rs', 'hybrid_collection_clarification.rs', 'hybrid_collection_inference.rs', 'hybrid_conditional.rs', 'hybrid_foreach.rs', 'hybrid_objective.rs', 'hybrid_report.rs', 'hybrid_research.rs', 'hybrid_reviewed_proposal.rs', 'hybrid_semantic_fields.rs', 'hybrid_workflow.rs', 'hybrid_workflow_adaptation.rs', 'hybrid_workflow_native_frontier.rs', 'hybrid_workflow_scheduling.rs', 'incremental_public_research.rs', 'integration.rs', 'integration_multilingual.rs', 'integration_office.rs', 'integration_report.rs', 'integration_source_ports.rs', 'integration_workflow_inference.rs', 'intrinsic_grammar.rs', 'knowledge_improvement.rs', 'knowledge_revision.rs', 'native_skill.rs', 'native_skill_exact_transport.rs', 'native_skill_observed_evaluation.rs', 'native_skill_observed_interface.rs', 'native_skill_observed_transfer.rs', 'native_workflow_reconfiguration.rs', 'next_discovery_supervisor.rs', 'objective_audit.rs', 'original_scope_question.rs', 'partner_tool_intelligence.rs', 'private_study_sources.rs', 'procedural_context_learning.rs', 'representation_case_identity.rs', 'research_evidence_graph.rs', 'research_explanatory_agenda.rs', 'research_explanatory_semantics.rs', 'research_goal_evaluation.rs', 'research_inquiry_grounding.rs', 'research_investigation.rs', 'research_missing_evidence.rs', 'research_projection_qualification.rs', 'research_question_roles.rs', 'research_relation_representation.rs', 'research_representation_study.rs', 'research_revision.rs', 'research_role_projection.rs', 'research_role_transfer.rs', 'research_source_language.rs', 'research_source_proof.rs', 'research_source_synthesis.rs', 'selective_competence.rs', 'source_acoustic_workflow_fields.rs', 'source_discovery.rs', 'source_shape_grammar.rs', 'state_delta_synthesis.rs', 'state_trace_synthesis.rs', 'structured_program_synthesis.rs', 'workflow_causal_diagnosis.rs']
    execution.update(cognition/path for path in competence_owned if (cognition/path).is_file())
    execution.update((root/"native/control-cognitive-execution-core/src").rglob("*.rs"))
    engineering.update(p for p in (cognition/(n+".rs") for n in ("science","feature_learning","protocol_learning")) if p.is_file())
    engineering.update(p for p in cognition.glob("science_*.rs") if p.is_file())
    workspace=set((cognition/"workspace").rglob("*.rs")) | {cognition/"workspace.rs"}
    for name in ("source_visual_objective","source_live_observation_demand","compositional_entailment","relational_observation","native_skill_observation","vision_ocr_lexical"):
        workspace.add(cognition/(name+".rs"));workspace.update((cognition/name).rglob("*.rs"))
    workspace.update((root/"native/control-workspace-core/src").rglob("*.rs"))
    memory=available_memory()
    cpus=available_cpus()
    return {name:profile(root,memory,cpus,files) for name,files in (
        ("control-intelligence",all_files-engineering-semantic-voice-execution-workspace),
        ("control-workspace-core",workspace),
        ("control-cognitive-execution-core",execution),
        ("control-engineering-core",engineering),
        ("control-semantic-core",semantic),
        ("control-voice-core",voice))}
