#!/usr/bin/env python3
"""Independent empirical context reference for a frozen native language study.

Uses only its exact original fit rows and frozen byte-piece vocabulary. No
model coefficients, external model, evaluation labels during reference
acquisition, or candidate activation. Compare on the exact separately frozen
original target sequence and ablation; token metrics aren't general language.
"""
import argparse
import collections
import hashlib
import heapq
import json
import math
import struct
from pathlib import Path


BOS, EOS, BASE = 256, 257, 258


def sha(b):
    return hashlib.sha256(b).hexdigest()


def load_rows(path, pin):
    data = path.read_bytes()
    if sha(data) != pin:
        raise ValueError('Selected original row source identity changed')
    rows = json.loads(data)
    if not rows or any(not row['source'] or not row['text'] for row in rows):
        raise ValueError('Exact original source rows required')
    return rows


def corpus_digest(rows):
    h = hashlib.sha256()
    for r in rows:
        for k in ('source', 'record', 'language', 'prefix', 'text'):
            raw = r[k].encode('utf-8')
            h.update(struct.pack('<Q', len(raw))); h.update(raw)
    return h.hexdigest()


def checkpoint(path, pin):
    with path.open('rb') as f:
        header = f.read(25)
        if len(header) != 25 or header[:8] != b'ASTSEQ01' or header[8] != 0:
            raise ValueError('Complete FP32 native checkpoint required')
        size, count = struct.unpack('<QQ', header[9:])
        if size > 100 << 20:
            raise ValueError('Unbounded native metadata')
        body = f.read(size)
        h = hashlib.sha256(header + body)
        remaining = count * 4
        while remaining:
            block = f.read(min(remaining, 1 << 20))
            if not block:
                raise ValueError('Truncated checkpoint')
            h.update(block); remaining -= len(block)
        if h.hexdigest() != pin or f.read(32) != h.digest() or f.read(1):
            raise ValueError('Frozen checkpoint fingerprint mismatch')
    meta = json.loads(body)
    if meta.get('fit_cursor') or not meta['updates'] or not meta['source_inventory_complete']:
        raise ValueError('Native candidate has not completed original fitting')
    return meta


class Tokenizer:
    def __init__(self, header):
        self.pieces = [bytes(p) for p in header['pieces']]
        self.merges = [tuple(x) for x in header['merges']]
        if len(self.pieces) != BASE + len(self.merges) or self.pieces[:256] != [bytes([x]) for x in range(256)]:
            raise ValueError('Native original byte vocabulary invalid')
        self.ranks = {}
        for rank, (a, b) in enumerate(self.merges):
            if a >= BASE + rank or b >= BASE + rank or self.pieces[a] + self.pieces[b] != self.pieces[BASE + rank]:
                raise ValueError('Invalid native merge identity')
            self.ranks.setdefault((a, b), rank)

    def encode(self, text):
        original = text.encode('utf-8'); ids = list(original); n = len(ids)
        if n < 2:
            return ids
        left = [i-1 for i in range(n)]; right = [i+1 for i in range(n)]; right[-1] = -1
        alive = [True] * n; queue = []
        def add(i):
            if i < 0 or not alive[i] or right[i] < 0:
                return
            rank = self.ranks.get((ids[i], ids[right[i]]))
            if rank is not None:
                heapq.heappush(queue, (rank, i))
        for i in range(n-1):
            add(i)
        while queue:
            rank, i = heapq.heappop(queue); j = right[i]
            if not alive[i] or j < 0 or not alive[j] or self.ranks.get((ids[i], ids[j])) != rank:
                continue
            ids[i] = BASE + rank; right[i] = right[j]; alive[j] = False
            if right[i] >= 0:
                left[right[i]] = i
            add(left[i]); add(i)
        result = [ids[i] for i in range(n) if alive[i]]
        if b''.join(self.pieces[i] for i in result) != original:
            raise ValueError('Original byte replay differs')
        return result

    def sequence(self, row, contextual=True):
        prefix = self.encode(row['prefix']) if contextual else []
        return [BOS] + prefix + self.encode(row['text']) + [EOS], len(prefix)


class Counts:
    def __init__(self):
        self.total = 0; self.next = collections.Counter()
    def add(self, target):
        self.total += 1; self.next[target] += 1
    def interpolate(self, target, backoff):
        if not self.total:
            return backoff
        k = len(self.next)
        return (self.next[target] + k * backoff) / (self.total + k)


class Reference:
    def __init__(self, vocab):
        self.vocab = vocab; self.uni = Counts(); self.bi = {}; self.tri = {}; self.top = None
    def add(self, a, b, target):
        self.uni.add(target)
        if b not in self.bi: self.bi[b] = Counts()
        self.bi[b].add(target)
        if a is not None:
            if (a,b) not in self.tri: self.tri[(a,b)] = Counts()
            self.tri[(a,b)].add(target)
    def finish(self):
        self.top = min(self.uni.next, key=lambda x: (-self.uni.next[x], x))
    def confidence(self, a, b, target):
        p = self.uni.interpolate(target, 1/self.vocab)
        if b in self.bi: p = self.bi[b].interpolate(target, p)
        if (a,b) in self.tri: p = self.tri[a,b].interpolate(target, p)
        return p
    def best(self, a, b):
        # Outside the observed rows probability is monotonically ordered by
        # the same backed-off distribution; one global best and row union
        # suffice to retain an exact maximum with deterministic tie order.
        choices = {0, self.top}
        if b in self.bi: choices.update(self.bi[b].next)
        if (a,b) in self.tri: choices.update(self.tri[a,b].next)
        return min(choices, key=lambda t: (-self.confidence(a,b,t), t))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for flag in ('fit', 'fit-sha256', 'evaluation', 'evaluation-sha256', 'checkpoint', 'checkpoint-sha256', 'output'):
        p.add_argument('--'+flag, required=True)
    args = p.parse_args(); meta = checkpoint(Path(args.checkpoint),args.checkpoint_sha256)
    fit = load_rows(Path(args.fit),args.fit_sha256)
    if corpus_digest(fit) != meta['source_digest']:
        raise ValueError('Exact original candidate fitting inventory differs')
    tok = Tokenizer(meta); model = Reference(len(tok.pieces)); fit_targets = 0
    for row in fit:
        ids, start = tok.sequence(row)
        for i in range(start,len(ids)-1):
            model.add(ids[i-1] if i else None,ids[i],ids[i+1]); fit_targets += 1
    model.finish()
    # The independent source is opened only after the empirical reference is
    # frozen, with all exact source and text overlaps rejected.
    held = load_rows(Path(args.evaluation),args.evaluation_sha256)
    sources = set(meta['source_ids']); textpins = set(meta['source_text_digests'])
    if any(sha(r['source'].encode()) in sources or sha(r['text'].encode()) in textpins or sha(r['prefix'].encode()) in textpins for r in held if r['prefix']) or any(sha(r['source'].encode()) in sources or sha(r['text'].encode()) in textpins for r in held):
        raise ValueError('Independent source overlaps original fitting inventory')
    cells = collections.defaultdict(lambda:[0,0,0.0])
    for row in held:
        for contextual in (True,False):
            if not contextual and not row['prefix']: continue
            ids,start = tok.sequence(row,contextual)
            for i in range(start,len(ids)-1):
                a=ids[i-1] if i else None; b=ids[i]; target=ids[i+1]
                hit=model.best(a,b)==target; loss=-math.log(max(1e-20,model.confidence(a,b,target)))
                keys = [('all','conditional'),(row['language'],'conditional')] if contextual else []
                if row['prefix']: keys.append(('contextual-subset','conditional' if contextual else 'ablated'))
                for key in keys:
                    cell=cells[key];cell[0]+=1;cell[1]+=hit;cell[2]+=loss
    scores=[{'scope':s,'mode':m,'tokens':v[0],'nextTokenAccuracy':v[1]/v[0],'meanCrossEntropy':v[2]/v[0],'perplexity':math.exp(v[2]/v[0])} for (s,m),v in sorted(cells.items()) if v[0]]
    result={'schema':'asterion.control.independent-empirical-native-reference/1','frozenCandidateSha256':args.checkpoint_sha256,'originalFitSha256':args.fit_sha256,'originalEvaluationSha256':args.evaluation_sha256,'reference':'interpolated-original-byte-piece-trigram','originalFitTargets':fit_targets,'exactFrozenVocabulary':True,'scores':scores,'externalModelUsed':False,'candidateWeightsUsedForPrediction':False,'generalLanguageQualified':False,'weightsUpdated':False,'candidateActivated':False}
    with Path(args.output).open('x') as out: json.dump(result,out,indent=2);out.write('\n')
    print(json.dumps(result,indent=2))


if __name__=='__main__': main()
