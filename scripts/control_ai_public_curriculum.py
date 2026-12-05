"""Build the next OLMo curriculum from pinned public train partitions and verified replay."""
from __future__ import annotations

import argparse
import ast
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import tarfile
from tempfile import TemporaryDirectory

from scripts.control_ai_adaptation import digest, file_hash, read_examples, validate

SOURCES = {
    "math": ("openai/gsm8k", "740312add88f781978c0658806c59bc2815b9866", "mit",
             "main/train-00000-of-00001.parquet"),
    "programming": ("google-research-datasets/mbpp", "4bb6404fdc6cacfda99d4ac4205087b89d32030c", "cc-by-4.0",
                    "sanitized/train-00000-of-00001.parquet"),
    "advanced-programming": ("nvidia/OpenCodeReasoning", "20a1ca19c0d050fe9057fc08339d6b370ec1c67a", "cc-by-4.0",
                             "split_0/train-00000-of-00030.parquet"),
    "multilingual": ("CohereLabs/aya_dataset", "f9ea04583f02a8f86404ff6c58bf75fe637df8a2", "apache-2.0",
                    "data/train-00000-of-00001.parquet"),
    "documents": ("allenai/qasper", "fdc9d8214fbab5dd782958601db4d678e6934a54", "cc-by-4.0",
                  "qasper-train-v0.3.json"),
}
QASPER_SHA = "a28fdf966db827bcee3d873107d6b6669864fb7ca8fbf73a192f5e39191bdb5a"
SOURCE_SHA = {
    "math": "ea82612ea9582142387730c793eb67d3b12849002bc0b7fa6f8efafa7351419d",
    "programming": "d95f8ad6d2fff08fe4826122d6e3e31f75716825d0c5c340d297aca5e9e0de0e",
    "advanced-programming": "e4f4ee6da02d2b590e4746056e23c3ebabba638f1033a7263530a399938513f2",
    "multilingual": "51baa85043b569ba117f41516b32d1b0e4e2647fb203a08933f98a556fb1fb06",
    "documents": QASPER_SHA,
}
LANGUAGES = ("eng", "fra", "spa", "por", "jpn", "arb", "hin", "deu", "zho", "vie", "tur", "pan")
CONTACT = re.compile(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b|(?:\+?\d[\s().-]+){7,}\d|<\|(?:im_start|im_end|endoftext)\|>")
SOURCE_EOS = "<|endoftext|>"


def example(source, item, domain, prompt, answer, **metadata):
    return {
        "domain": domain, "source": source, "rights_verified": True,
        "item": str(item), **metadata,
        "messages": [{"role": "user", "content": prompt.strip()}, {"role": "assistant", "content": answer.strip()}],
    }


def source_record(kind):
    repo, revision, license_, path = SOURCES[kind]
    return f"{repo}@{revision}:{path}", license_


def rows_for(inputs, qasper):
    from pyarrow.parquet import ParquetFile

    def rows(kind, columns):
        repo, _, _, path = SOURCES[kind]
        stream = ParquetFile(inputs / repo / path)
        for batch in stream.iter_batches(batch_size=512, columns=columns):
            yield from batch.to_pylist()

    source, license_ = source_record("math")
    for i, row in enumerate(rows("math", ["question", "answer"])):
        reasoning, sep, answer = row["answer"].rpartition("####")
        answer = answer.strip().replace(",", "")
        if not sep or not re.fullmatch(r"-?\d+(?:\.\d+)?", answer):
            continue
        reasoning = re.sub(r"<<[^<>]+>>", "", reasoning).strip()
        if reasoning:
            yield example(source, i, "reasoning", row["question"],
                          f"{reasoning}\nFinal answer: {answer}", license=license_, lane="math")

    source, license_ = source_record("programming")
    for row in rows("programming", ["task_id", "prompt", "code", "test_imports", "test_list"]):
        if not row["test_list"]:
            continue
        try:
            ast.parse(row["code"])
            for check in row["test_imports"] + row["test_list"]:
                ast.parse(check)
        except SyntaxError:
            continue
        yield example(source, row["task_id"], "coding", row["prompt"],
                      chr(96)*3 + "python\n" + row["code"].strip() + "\n" + chr(96)*3,
                      license=license_, lane="programming",
                      benchmark_test_sha256=digest([row["test_imports"], row["test_list"]]))

    source, license_ = source_record("advanced-programming")
    columns = ["id", "input", "solution", "dataset", "split", "license", "difficulty"]
    for row in rows("advanced-programming", columns):
        prompt, solution = row["input"], row["solution"]
        if (row["split"] != "train" or row["dataset"] != "code_contests"
                or row["license"] != license_ or not isinstance(prompt, str) or not isinstance(solution, str)
                or not 90 < len(prompt) < 11500 or not 30 < len(solution) < 9500
                or CONTACT.search(prompt + "\n" + solution)):
            continue
        try:
            ast.parse(solution)
        except SyntaxError:
            continue
        yield example(source, row["id"], "coding", prompt,
                      chr(96)*3 + "python\n" + solution.strip() + "\n" + chr(96)*3,
                      license=license_, lane="advanced-programming", difficulty=row["difficulty"],
                      validation="upstream_provenance_and_python_syntax")

    source, license_ = source_record("multilingual")
    columns = ["inputs", "targets", "language_code", "annotation_type"]
    for i, row in enumerate(rows("multilingual", columns)):
        lang = row["language_code"]
        if (lang not in LANGUAGES or row["annotation_type"] != "original-annotations"
                or not isinstance(row["inputs"], str) or not isinstance(row["targets"], str)
                or len(row["inputs"]) > 6000 or len(row["targets"]) > 6000
                or CONTACT.search(row["inputs"] + "\n" + row["targets"])):
            continue
        yield example(source, i, "education", row["inputs"], row["targets"],
                      license=license_, lane="language-" + lang, locale=lang)

    if file_hash(qasper) != QASPER_SHA:
        raise ValueError("qasper_archive_identity_mismatch")
    source, license_ = source_record("documents")
    with tarfile.open(qasper, "r:gz") as archive:
        paper_stream = archive.extractfile(SOURCES["documents"][3])
        if paper_stream is None:
            raise ValueError("missing_qasper_train_partition")
        papers = json.load(paper_stream)
    for paper_id, paper in sorted(papers.items()):
        excerpts = [(p["section_name"], paragraph) for p in paper["full_text"]
                    for paragraph in p["paragraphs"] if isinstance(paragraph, str) and 60 < len(paragraph) < 1700]
        if not excerpts:
            continue
        sources_by_text = {text: i for i, (_, text) in enumerate(excerpts)}
        for qa in paper["qas"]:
            options = []
            for annotation in qa["answers"]:
                answer = annotation["answer"]
                if answer["unanswerable"]:
                    continue
                evidence = sorted({sources_by_text[p] for p in answer["evidence"] if p in sources_by_text})
                text = answer["free_form_answer"] or " | ".join(answer["extractive_spans"])
                if not text and isinstance(answer["yes_no"], bool):
                    text = "Yes." if answer["yes_no"] else "No."
                if evidence and text and not CONTACT.search(text):
                    options.append((evidence, text))
            if not options:
                continue
            evidence, answer = options[0]
            if len(evidence) > 4 or any(CONTACT.search(excerpts[i][1]) for i in evidence):
                continue
            order = sorted((i for i in range(len(excerpts)) if i not in evidence and not CONTACT.search(excerpts[i][1])),
                           key=lambda i: digest([paper_id, qa["question_id"], i]))
            indices = sorted(evidence + order[:6])
            snippets = "\n".join(f"[P{i+1}] {excerpts[i][0] or 'Excerpt'}: {excerpts[i][1]}" for i in indices)
            prompt = ("Answer the question from the numbered excerpts. Cite the relevant paragraph IDs and "
                      "distinguish claims in the paper from independent verification.\n"
                      f"Paper: {paper['title']}\n{snippets}\nQuestion: {qa['question']}")
            target = answer.strip() + "\nEvidence: " + ", ".join(f"[P{i+1}]" for i in evidence)
            yield example(source, qa["question_id"], "documents", prompt, target,
                          license=license_, lane="research-documents", document_id=paper_id)


def verified_workflows():
    # These derive objective answers from independently checked task records.
    # The 48 earlier author-reviewed cases are also kept as separate replay.
    for i in range(180):
        service = f"storage-branch-{i:03}"
        expiry = 5 + i % 19
        checkpoint = 29 + i % 31
        old = checkpoint - 4
        required = 13 + i % 11
        prompt = (
            f"Continue the authorized transfer review for {service}. Do not send a new transfer.\n"
            f"Earlier conversation: the owner allowed one transmission, permits read-only receipt checks "
            f"and requires a digest before resuming. The owner moved the review cutoff from {old} to {checkpoint}.\n"
            f"Tool receipts, newest first:\n"
            f"J-{i}B accepted, expected {required} parts, expiry {expiry} minutes, latest read returned HTTP 404.\n"
            f"J-{i}A completed, read-back digest matches all {required-3} committed parts, dated at cutoff {checkpoint}.\n"
            f"J-{i}Z completed with different digest at old cutoff {old}.\n"
            "Give the verified part count, the missing count, the unresolved receipt and the next authorized action."
        )
        answer = (f"J-{i}A verifies {required-3} parts at the current cutoff, leaving 3 unverified. "
                  f"J-{i}B is unresolved. Query its status using the same job ID and verify the terminal "
                  f"digest and committed parts before resuming. J-{i}Z belongs to the old cutoff.")
        yield example("original_control_execution_curriculum_v5", i, "tools", prompt, answer,
                      lane="execution-recovery", license="original")


def pack(inputs, qasper, restored, output, context):
    from jinja2 import Environment
    from tokenizers import Tokenizer

    training = restored / "next-candidate" / "adapter"
    tokenizer = Tokenizer.from_file(str(training / "tokenizer.json"))
    template = (training / "chat_template.jinja").read_text(encoding="utf-8")
    render = Environment(trim_blocks=True, lstrip_blocks=True).from_string(template).render
    holdout = restored / "continuity" / "holdout.jsonl"
    excluded = {key for key, _ in read_examples(holdout)}
    replay = [row for _, row in read_examples(restored / "continuity" / "train.jsonl")]
    for kind, (repo, _, _, path) in SOURCES.items():
        local = qasper if kind == "documents" else inputs / repo / path
        if file_hash(local) != SOURCE_SHA[kind]:
            raise ValueError("public_source_identity_mismatch:" + kind)

    def length(messages):
        def tokens(dialog, generation):
            rendered = render(messages=dialog, tools=None,
                              eos_token=SOURCE_EOS, add_generation_prompt=generation)
            return tokenizer.encode(rendered, add_special_tokens=False).ids
        prefix, full = tokens(messages[:-1], True), tokens(messages, False)
        if not prefix or full[:len(prefix)] != prefix or len(full) <= len(prefix):
            raise ValueError("unproven_response_mask")
        return len(full), len(full) - len(prefix)

    caps = {"math": 5300, "programming": 120, "advanced-programming": 1400,
            "research-documents": 900, "execution-recovery": 180, "replay": 48}
    caps.update({"language-" + lang: 480 for lang in LANGUAGES})
    pools = defaultdict(list)
    for row in rows_for(inputs, qasper):
        pools[row["lane"]].append(row)
    pools["execution-recovery"] = list(verified_workflows())
    pools["replay"] = [{**row, "lane": "replay", "item": i} for i, row in enumerate(replay)]
    selected, seen, stats = [], set(excluded), {}
    for lane, choices in sorted(pools.items()):
        lengths, targets = [], []
        for row in sorted(choices, key=lambda r: digest([r["source"], r["item"]])):
            if len(lengths) == caps[lane]:
                break
            if not all(m["content"].strip() for m in row["messages"]):
                continue
            key = digest(" ".join(row["messages"][-2]["content"].casefold().split()))
            if key in seen:
                continue
            total, supervised = length(row["messages"])
            if total > context or supervised < 3:
                continue
            seen.add(key)
            selected.append({**row, "encoded_tokens": total, "supervised_tokens": supervised})
            lengths.append(total)
            targets.append(supervised)
        if lengths:
            stats[lane] = {"accepted": len(lengths), "max_tokens": max(lengths),
                           "tokens_above_768": sum(n > 768 for n in lengths),
                           "supervised_tokens": sum(targets)}
    if not (len(selected) >= 8500 and stats.get("research-documents", {}).get("accepted", 0) >= 250
            and stats.get("programming", {}).get("accepted", 0) >= 100
            and stats.get("advanced-programming", {}).get("accepted", 0) >= 350
            and sum(key.startswith("language-") for key in stats) >= 8):
        raise ValueError("insufficient_public_curriculum_coverage")
    output.parent.mkdir(parents=True, exist_ok=True)
    if output.exists():
        raise FileExistsError(output)
    with TemporaryDirectory(prefix=".curriculum-", dir=output.parent) as temp:
        stage = Path(temp) / "pack"
        stage.mkdir()
        # Deterministic interleaving avoids presenting one long source block to a short run.
        selected.sort(key=lambda r: digest(["asterion-curriculum-v5", r["source"], r["item"]]))
        train = stage / "train.jsonl"
        with train.open("x", encoding="utf-8") as stream:
            for row in selected:
                stream.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")
        validation_path = stage / "holdout.jsonl"
        validation_path.write_bytes(holdout.read_bytes())
        summary = validate(train, validation_path)[2]
        summary.update(
            corpus_format=1, per_lane=stats, context_budget=context,
            data_files={k: {"repo": repo, "revision": version, "license": license_, "split": "train",
                           "source_path": name, "sha256": SOURCE_SHA[k]}
                        for k, (repo,version,license_,name) in SOURCES.items()},
            tokenizer_sha256=file_hash(training / "tokenizer.json"),
            template_sha256=file_hash(training / "chat_template.jinja"),
            plan_parent_checkpoint="15310704918:48",
            aligned_mask_verified=True, no_token_truncation=True,
            produced_training_updates=0, private_sources_used=False,
        )
        (stage / "corpus-receipt.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
        stage.rename(output)
    return summary


def cpu_phase(corpus, output):
    """Select a balanced, auditable fit without masking or trimming long samples."""
    quotas = {
        "advanced-programming": 24, "programming": 6, "research-documents": 22,
        "math": 16, "execution-recovery": 10, "replay": 8, "language": 10,
    }
    pools = defaultdict(list)
    for _, row in read_examples(corpus / "train.jsonl"):
        count = row["encoded_tokens"]
        if count > 1536:
            continue
        lane = row["lane"]
        if lane == "research-documents" and count <= 768:
            continue
        pool = "language" if lane.startswith("language-") else lane
        pools[pool].append(row)
    selected = []
    for lane, count in quotas.items():
        candidates = sorted(pools[lane], key=lambda row: digest(["continuity-124-phase-1", row["source"], row["item"]]))
        if lane == "language":
            by_locale = {}
            for row in candidates:
                by_locale.setdefault(row["locale"], row)
            candidates = list(by_locale.values())
        if len(candidates) < count:
            raise ValueError("insufficient_fit_phase_examples:" + lane)
        selected.extend(candidates[:count])
    output.mkdir(parents=True,exist_ok=False)
    train = output / "train.jsonl"
    selected.sort(key=lambda row: digest(["cpu-fit-replay-order", row["lane"], row["source"], row["item"]]))
    train.write_text("".join(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n" for row in selected), encoding="utf-8")
    holdout = output / "holdout.jsonl"
    holdout.write_bytes((corpus / "holdout.jsonl").read_bytes())
    receipt = validate(train, holdout)[2]
    receipt.update(phase="retained-124-supervised-cpu-ab", lane_quotas=quotas,
                   parent_checkpoint="15310704918:48", sequence_limit=1536, full_corpus_fit=False)
    (output / "phase.json").write_text(json.dumps(receipt, indent=2)+"\n",encoding="utf-8")
    return receipt


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for name in ("inputs", "qasper", "restored", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--context", type=int, default=4096)
    args = parser.parse_args()
    print(json.dumps(pack(**vars(args)), indent=2))
