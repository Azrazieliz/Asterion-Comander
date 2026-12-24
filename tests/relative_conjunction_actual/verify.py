"""Actual native interactive language transfer. No supplied syntax graphs,
semantic atoms, rules, generated answers or user-confirmed interpretation."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ap = argparse.ArgumentParser()
ap.add_argument('kernel', type=Path)
ap.add_argument('output', type=Path)
ap.add_argument('--source-context', type=Path, help='Reuse actual prior native conversation context (not synthetic facts).')
args = ap.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
assertions = [
    ('Atlas is a device.', 'be', 'atlas', 'a device'),
    ('Nova is a device.', 'be', 'nova', 'a device'),
    ('Lyra is a service.', 'be', 'lyra', 'a service'),
    ('Mira owns Atlas.', 'own', 'mira', 'atlas'),
    ('Omar owns Nova.', 'own', 'omar', 'nova'),
    ('Ada owns Lyra.', 'own', 'ada', 'lyra'),
    ('Vera uses Atlas.', 'use', 'vera', 'atlas'),
    ('Vera uses Lyra.', 'use', 'vera', 'lyra'),
    ('Atlas serves Paris.', 'serve', 'atlas', 'paris'),
    ('Nova serves Lyon.', 'serve', 'nova', 'lyon'),
    ('Lyra serves Paris.', 'serve', 'lyra', 'paris'),
    ('Paris is a city.', 'be', 'paris', 'a city'),
    ('Lyon is a city.', 'be', 'lyon', 'a city'),
    ('Paris hosts Orion.', 'host', 'paris', 'orion'),
    ('Lyon hosts Vega.', 'host', 'lyon', 'vega'),
]
questions = [
    ('Who owns the device that Vera uses?', {'mira'}, 1),
    ('Who owns the device that serves Paris?', {'mira'}, 1),
    ('Who owns the device that serves the city that hosts Orion?', {'mira'}, 2),
    ('Who owns the device that serves the city that hosts Vega?', {'omar'}, 2),
    ('Who owns the device that serves the city that hosts Atlas?', set(), 2),
    ('Who owns the service that Vera uses?', {'ada'}, 1),
]
grant = {'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
proc = subprocess.Popen([str(args.kernel.resolve()), '--host-continuation'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
context = {} if args.source_context is None else json.loads(args.source_context.read_text())

def turn(index, text):
    global context
    request = {'operation':'cognition.interact', 'text':text, 'sourceId':'utterance:'+hashlib.sha256((str(index)+':'+text).encode()).hexdigest(), 'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
    for _ in range(120):
        proc.stdin.write(json.dumps(request)+'\n'); proc.stdin.flush()
        receipt = json.loads(proc.stdout.readline()); assert receipt['ok'], receipt.get('error')
        result = receipt['result']
        if result['state'] not in ('suspended','in_progress'):
            break
        request = {'operation':'cognition.interact', 'checkpoint':result['checkpoint'], 'grant':grant}
    context = result['context']
    (args.output/f'{index}.json').write_text(json.dumps({k:result[k] for k in ('schema','phase','meaning','grounding','state','answer','answers','blocked','interpretations')},indent=2))
    print(json.dumps({'text':text,'state':result['state'],'answer':result['answer'],'status':result['answers'].get('status'),'atoms':result['meaning'].get('atoms',[])}),flush=True)
    return result

try:
    if args.source_context is None:
        for i,(text,predicate,a,b) in enumerate(assertions):
            result = turn(i,text)
            assert result['state']=='answered' and result['answers']['status']=='supported'
            assert {'predicate':predicate,'arguments':[a,b],'negative':False} in result['meaning']['atoms']
        (args.output/'source-context.json').write_text(json.dumps(context))
    for i,(text,expected,links) in enumerate(questions,len(assertions)):
        result = turn(i,text)
        assert result['state']=='answered',result['state']
        assert result['meaning'].get('relativeConjunction') is True,result['meaning']
        source = result['interpretations'][0]['sourceOpenFrame']
        assert source['completeSourceCoverage'] and len(source['grammaticalRelativeBindings'])==links
        assert len(source['nominalClassEvidence'])==links
        answer = result['answers']
        assert answer['closureComplete'] is True
        actual = {s['bindings']['answer'] for s in answer.get('solutions',[]) if 'answer' in s['bindings']}
        assert actual==expected,(text,actual,expected)
        assert answer['status']==('supported' if expected else 'unknown')
        if expected:
            assert all(len(s['evidence'])==links*2+1 for s in answer['solutions'])
    print('PASS: independently stated source facts; typed, source-covered relative clauses; nested multi-hop proof joins; class distractor exclusion; explicit missing source remained unknown.',flush=True)
finally:
    proc.stdin.close();proc.wait()
