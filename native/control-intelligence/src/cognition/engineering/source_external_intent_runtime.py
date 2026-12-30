"""Local inert coordinator for a generated source-bound external intent.

This module cannot make network calls, acquire credentials, or establish that
an external operation executed. Every reviewed hand-off and observation is an
explicit independently supplied input. SQLite provides local continuity.
"""
import contextlib
import base64
import datetime
import ipaddress
import re
import copy
import email.utils
import hashlib
import json
import math
from pathlib import Path
import sqlite3
import time
import uuid

_raw = Path(__file__).with_name('external_intent_manifest.json').read_bytes()
if hashlib.sha256(_raw).hexdigest() != EXPECTED_SOURCE_MANIFEST_SHA256:
    raise RuntimeError('exact original external intent manifest changed')
PLAN = json.loads(_raw)
if PLAN['schema'] != 'asterion.control.source-external-intent-contract/1' or PLAN['networkExecutionAuthorized'] is not False or PLAN['actualTransportImplemented'] is not False:
    raise RuntimeError('original inert source contract required')
OPS = {r['operationId']: r for r in PLAN['operations']}
MISSING = object()


def canonical(x):
    return json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(',', ':'), allow_nan=False)


def pin(x):
    return hashlib.sha256(canonical(x).encode('utf-8')).hexdigest()


def _get(x, path):
    if path == '':
        return x
    if not path.startswith('/'):
        return MISSING
    for p in path[1:].split('/'):
        name = p.replace('~1', '/').replace('~0', '~')
        if type(x) is not dict or name not in x:
            return MISSING
        x = x[name]
    return x


def _assign(x, path, value):
    if not path.startswith('/'):
        raise ValueError('original target input member path required')
    keys = [k.replace('~1', '/').replace('~0', '~') for k in path[1:].split('/')]
    for key in keys[:-1]:
        if type(x) is not dict:
            raise ValueError('original target input parent is not an object')
        x = x.setdefault(key, {})
    if type(x) is not dict:
        raise ValueError('original target input parent is not an object')
    if keys[-1] in x and not _same(x[keys[-1]], value):
        raise ValueError('original public input conflicts with observed response binding')
    x[keys[-1]] = copy.deepcopy(value)


def _same(a, b):
    return canonical(a) == canonical(b)


def shape(s, v):
    k = s.get('kind')
    if k == 'any':
        return True
    if k == 'null':
        return v is None
    if k == 'boolean':
        return type(v) is bool
    if k == 'string':
        return type(v) is str
    if k == 'integer':
        return type(v) is int and s.get('minimum', -(1 << 63)) <= v <= s.get('maximum', (1 << 63) - 1)
    if k == 'unsignedInteger':
        return type(v) is int and s.get('minimum', 0) <= v <= s.get('maximum', (1 << 64) - 1)
    if k == 'number':
        return type(v) is int or (type(v) is float and math.isfinite(v))
    if k == 'array':
        return type(v) is list and ('length' not in s or len(v) == s['length']) and all(shape(s['items'], x) for x in v)
    if k == 'record':
        fs = s['fields']
        return type(v) is dict and (s['additional'] or set(v) <= set(fs)) and all((n not in v and n in s.get('optionalFields', [])) or (n in v and shape(t, v[n])) for n, t in fs.items())
    if k == 'union':
        return any(shape(o, v) for o in s['options'])
    return False


def validates(spec, value):
    if not shape(spec['shape'], value):
        return False
    rules = spec.get('constraints', {})
    if 'enum' in rules and not any(_same(value, x) for x in rules['enum']):
        return False
    if value is None:
        return spec['actualNullable'] or spec['actualWireType'] == 'null'
    kind = spec['actualWireType']
    if kind == 'string' and spec.get('actualFormat'):
        fmt = spec['actualFormat']
        try:
            if fmt == 'date':
                if not re.fullmatch(r'\d{4}-\d{2}-\d{2}', value, re.ASCII):
                    return False
                datetime.date.fromisoformat(value)
            elif fmt == 'date-time':
                if not re.fullmatch(r'\d{4}-\d{2}-\d{2}[Tt]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:[Zz]|[+-]\d{2}:\d{2})', value, re.ASCII):
                    return False
                datetime.datetime.fromisoformat(value.replace('z','Z').replace('Z','+00:00'))
            elif fmt == 'uuid':
                if not re.fullmatch(r'[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}',value):
                    return False
                uuid.UUID(value)
            elif fmt == 'byte':
                if base64.b64encode(base64.b64decode(value,validate=True)).decode('ascii') != value:
                    return False
            elif fmt in ('ipv4','ipv6'):
                if '%' in value or ipaddress.ip_address(value).version != (4 if fmt == 'ipv4' else 6):
                    return False
            else:
                return False
        except (ValueError,TypeError):
            return False
    if kind in ('integer', 'number'):
        if 'minimum' in rules and value < rules['minimum'] or 'maximum' in rules and value > rules['maximum']:
            return False
    if kind in ('array', 'object', 'string'):
        unit = {'array':'Items', 'object':'Properties', 'string':'Length'}[kind]
        if len(value) < rules.get('min' + unit, 0) or 'max' + unit in rules and len(value) > rules['max' + unit]:
            return False
    if kind == 'array':
        if rules.get('uniqueItems') and len({canonical(x) for x in value}) != len(value):
            return False
        return all(validates(spec['childValidators'], x) for x in value)
    if kind == 'object':
        return all(k not in value or validates(child, value[k]) for k, child in spec['childValidators'].items())
    return True


def match_status(selector, status):
    if selector == str(status):
        return True
    return len(selector) == 3 and selector[1:] == 'XX' and selector[0].isdigit() and int(selector[0]) == status // 100


def response_spec(op, status):
    # Unrepresented exact status must not silently fall through to a generic
    # response whose shape would incorrectly validate the observation.
    candidates = [str(status), str(status // 100) + 'XX', 'default']
    blocked = {r['status'] for r in op['actualUnresolvedResponseStatuses']}
    for key in candidates:
        if key in blocked:
            return None, key
        if key in op['responses']:
            return op['responses'][key], key
    return None, None


def retry_after(headers, now):
    # Not a scheduler or permission to replay: only source observation of
    # a read's earliest possible manually reviewed renewed attempt.
    raw = next((v for k, v in headers.items() if k.lower() == 'retry-after'), None)
    if raw is None:
        return now
    if type(raw) is not str:
        raise ValueError('original Retry-After observation must be textual')
    if raw.isascii() and raw.isdigit():
        return now + int(raw)
    date = email.utils.parsedate_to_datetime(raw)
    if date.tzinfo is None:
        raise ValueError('original Retry-After date has no timezone')
    return max(now, date.timestamp())


def _observe_binding(binding, public, tasks):
    kind = binding['kind']
    if kind == 'original-public-value':
        return _get(public, binding['path'])
    if kind == 'original-status-dependent-response-link':
        producer = tasks[binding['producerOperation']]
        if producer['phase'] != 'observed-success':
            raise ValueError('original linked producer unresolved')
        alternatives = [r for r in binding['alternatives'] if r['statusSelector'] == producer['responseSelector']]
        if len(alternatives) != 1:
            raise ValueError('actual original response status has no unique typed source link')
        return _observe_binding(alternatives[0],public,tasks)
    if kind == 'original-response-link':
        producer = tasks[binding['producerOperation']]
        if producer['phase'] != 'observed-success':
            raise ValueError('original linked producer unresolved')
        observed = producer['observation']
        if producer['responseSelector'] != binding['statusSelector']:
            raise ValueError('original response link does not apply to observed producer status')
        return _get(observed.get('body'), binding['path'])
    if kind == 'ambiguous-original-response-link':
        raise ValueError('competing original response links need a source clarification')
    return MISSING


def _choose(bound, explicit, name, required):
    if bound is not MISSING:
        if explicit is not MISSING and not _same(explicit, bound):
            raise ValueError('explicit input conflicts with exact original source binding: ' + name)
        return bound
    if explicit is MISSING and required:
        raise ValueError('unresolved original typed intent value: ' + name)
    return explicit


def _assemble_body(contract, explicit, public, tasks):
    binding = contract['actualSourceBinding']
    if binding['kind'] != 'original-record-assembly':
        return _choose(_observe_binding(binding, public, tasks), explicit, 'request body', contract['required'])
    if explicit is not MISSING and type(explicit) is not dict:
        raise ValueError('original assembled JSON body requires an object')
    value = {} if explicit is MISSING else copy.deepcopy(explicit)
    for name, binding in binding['fields'].items():
        bound = _observe_binding(binding, public, tasks)
        if bound is not MISSING:
            value[name] = _choose(bound, value.get(name, MISSING), name, False)
    if not contract['required'] and not value and explicit is MISSING:
        return MISSING
    return value


def prepare_intent(op, public, tasks, explicit):
    if type(explicit) is not dict or set(explicit) - {'parameters','body'}:
        raise ValueError('exact typed intent input record required')
    supplied = explicit.get('parameters', {})
    if type(supplied) is not dict or any(type(v) is not dict for v in supplied.values()):
        raise ValueError('original parameter inputs by declared location required')
    declared = {(r['location'], r['name']) for r in op['parameters']}
    if any((loc, name) not in declared for loc, values in supplied.items() for name in values):
        raise ValueError('undeclared original parameter input')
    result = {}
    for row in op['parameters']:
        loc, name = row['location'], row['name']
        value = _choose(_observe_binding(row['actualSourceBinding'], public, tasks), supplied.get(loc, {}).get(name, MISSING), name, row['required'])
        if value is not MISSING:
            if not validates(row['validator'], value):
                raise ValueError('original parameter type mismatch: ' + name)
            if loc == 'header' and type(value) is str and any(ord(c) < 32 or ord(c) == 127 for c in value):
                raise ValueError('invalid original header value')
            result.setdefault(loc, {})[name] = value
    body = explicit.get('body', MISSING)
    if op['requestBody'] is None:
        if body is not MISSING:
            raise ValueError('original source operation does not declare a body')
    else:
        body = _assemble_body(op['requestBody'], body, public, tasks)
    contract = {'method':op['method'], 'operationId':op['operationId'], 'originalReviewedServiceBaseUrl':PLAN['actualOriginalServiceBaseUrl'], 'pathTemplate':op['pathTemplate'], 'typedParameters':result, 'actualCredentialContracts':op['actualCredentialContracts'], 'actualOriginalSecurityChoices':op['actualOriginalSecurityChoices'], 'actualNetworkAuthority':False, 'actualTransportIncluded':False}
    if body is not MISSING:
        if not validates(op['requestBody']['validator'], body):
            raise ValueError('original request body type or constraint mismatch')
        contract['body'] = body
    return contract


class Journal:
    def __init__(self, path):
        # Explicit local persistence location only. No path is chosen by
        # the generated service description or by a remote observation.
        self.path = str(path)
        with self.transaction() as db:
            db.execute('CREATE TABLE IF NOT EXISTS external_intent_runs(id TEXT PRIMARY KEY, manifest TEXT NOT NULL, revision INTEGER NOT NULL, body TEXT NOT NULL)')
            db.execute('CREATE TABLE IF NOT EXISTS external_intent_events(run TEXT NOT NULL, revision INTEGER NOT NULL, event TEXT NOT NULL, PRIMARY KEY(run,revision))')

    @contextlib.contextmanager
    def transaction(self):
        db = sqlite3.connect(self.path, isolation_level=None, timeout=10)
        db.execute('PRAGMA busy_timeout=10000')
        db.execute('PRAGMA synchronous=FULL')
        try:
            db.execute('BEGIN IMMEDIATE')
            yield db
            db.commit()
        except BaseException:
            db.rollback()
            raise
        finally:
            db.close()

    def create(self, public):
        if PLAN['actualOriginalPublicInputShape']['kind'] == 'record' and type(public) is not dict or PLAN['actualOriginalPublicInputShape']['kind'] != 'record' and not shape(PLAN['actualOriginalPublicInputShape'],public):
            raise ValueError('original local public input shape required')
        if PLAN['actualOriginalLinkedOperationOrder'] is None or PLAN['actualOriginalServiceBaseUrl'] is None or PLAN['actualUnresolvedOriginalServiceObligations'] or not OPS:
            raise ValueError('original incomplete or ambiguous service contract cannot prepare hand-offs')
        ident = uuid.uuid4().hex
        body = {'id':ident, 'revision':0, 'public':copy.deepcopy(public), 'tasks':{name:{'phase':'pending', 'attempt':0} for name in OPS}, 'actualExternalEffectIndependentlyVerified':False}
        with self.transaction() as db:
            db.execute('INSERT INTO external_intent_runs VALUES(?,?,?,?)', (ident,EXPECTED_SOURCE_MANIFEST_SHA256,0,canonical(body)))
            db.execute('INSERT INTO external_intent_events VALUES(?,?,?)', (ident,0,canonical({'event':'create-inert-local-intent-run'})))
        return body

    def _read(self, db, ident):
        row = db.execute('SELECT manifest,revision,body FROM external_intent_runs WHERE id=?',(ident,)).fetchone()
        if row is None:
            raise ValueError('unknown original intent run')
        if row[0] != EXPECTED_SOURCE_MANIFEST_SHA256:
            raise ValueError('different exact original service source revision')
        body = json.loads(row[2])
        if body['id'] != ident or body['revision'] != row[1]:
            raise ValueError('original intent state lineage inconsistent')
        return body

    def inspect(self, ident):
        with self.transaction() as db:
            return self._read(db, ident)

    def history(self, ident):
        with self.transaction() as db:
            self._read(db, ident)
            return [json.loads(r[0]) for r in db.execute('SELECT event FROM external_intent_events WHERE run=? ORDER BY revision',(ident,))]

    def _event(self, ident, revision, operation, label, apply):
        if type(revision) is not int:
            raise ValueError('exact local run revision required')
        with self.transaction() as db:
            run = self._read(db, ident)
            if revision != run['revision']:
                raise ValueError('stale original intent state revision')
            if operation not in OPS:
                raise ValueError('unknown original operation identity')
            event = apply(run, OPS[operation], run['tasks'][operation])
            run['revision'] += 1
            updated = db.execute('UPDATE external_intent_runs SET revision=?,body=? WHERE id=? AND revision=?', (run['revision'],canonical(run),ident,revision))
            if updated.rowcount != 1:
                raise ValueError('original intent revision conflict')
            db.execute('INSERT INTO external_intent_events VALUES(?,?,?)', (ident,run['revision'],canonical({'event':label,'operationId':operation,'priorRevision':revision,'observation':event})))
        return run

    def prepare(self, ident, revision, operation, explicit):
        def apply(run, op, task):
            if task['phase'] not in ('pending','read-retry-eligible') or time.time() < task.get('eligibleAfter',0):
                raise ValueError('original task cannot prepare a new intent now')
            if op['actualPotentialMutation'] and task['attempt']:
                raise ValueError('potentially applied mutation is never automatically replayed')
            if any(run['tasks'][producer]['phase'] != 'observed-success' for producer in op['actualSourceDependencies']):
                raise ValueError('unresolved original source dependency')
            descriptor = prepare_intent(op,run['public'],run['tasks'],explicit)
            attempt = task['attempt'] + 1
            ticket = pin({'manifest':EXPECTED_SOURCE_MANIFEST_SHA256,'run':ident,'operation':operation,'attempt':attempt,'sourceRevision':revision,'descriptor':descriptor})
            task.clear()
            task.update({'phase':'awaiting-review','attempt':attempt,'ticket':ticket,'descriptor':descriptor,'actualExternalExecutionAuthorized':False})
            return {'ticket':ticket}
        return self._event(ident,revision,operation,'prepare-inert-intent',apply)

    def record_review(self, ident, revision, operation, ticket, independent_review_reference):
        def apply(run, op, task):
            if task['phase'] != 'awaiting-review' or ticket != task['ticket'] or type(independent_review_reference) is not str or not independent_review_reference.strip():
                raise ValueError('exact independently reviewed intent reference required')
            task.update({'phase':'review-recorded','actualIndependentReviewReference':independent_review_reference,'actualReviewAuthorityIndependentlyVerified':False})
            return {'ticket':ticket,'reference':independent_review_reference}
        return self._event(ident,revision,operation,'record-external-review-reference-not-authority',apply)

    def record_handoff(self, ident, revision, operation, ticket, external_host_reference):
        def apply(run, op, task):
            if task['phase'] != 'review-recorded' or ticket != task['ticket'] or type(external_host_reference) is not str or not external_host_reference.strip():
                raise ValueError('exact reviewed intent and independent handoff reference required')
            task.update({'phase':'awaiting-observation','actualReportedExternalHostReference':external_host_reference,'actualHostAuthorityIndependentlyVerified':False})
            return {'ticket':ticket,'reference':external_host_reference}
        return self._event(ident,revision,operation,'record-unverified-external-handoff-reference',apply)

    def recover_uncertain(self, ident, revision, operation, ticket, observation_reference):
        # Interrupted or timed-out handoff has no execution outcome. The
        # journal must not silently enqueue a new mutation attempt.
        def apply(run, op, task):
            if task['phase'] != 'awaiting-observation' or ticket != task['ticket'] or type(observation_reference) is not str or not observation_reference.strip():
                raise ValueError('exact unresolved handoff reference required')
            if op['actualPotentialMutation']:
                task['phase'] = 'needs-reconciliation'
            else:
                task['phase'] = 'read-retry-eligible'
                task['eligibleAfter'] = time.time()
            task['actualUncertainOutcomeReference'] = observation_reference
            return {'ticket':ticket,'reference':observation_reference,'actualExternalOutcomeKnown':False}
        return self._event(ident,revision,operation,'record-interrupted-unverified-handoff',apply)

    def record_observation(self, ident, revision, operation, ticket, observation):
        # Independently supplied observations are typed/correlated here; this
        # does not authenticate their external origin or establish an effect.
        def apply(run, op, task):
            required = {'sourceReference','status','headers'}
            if task['phase'] not in ('awaiting-observation','needs-reconciliation','cancel-requested-reconciliation','read-retry-eligible') or ticket != task['ticket'] or type(observation) is not dict or not required <= set(observation) or set(observation) - required - {'body'}:
                raise ValueError('exact original handoff and observation envelope required')
            source, status, headers = observation['sourceReference'], observation['status'], observation['headers']
            if type(source) is not str or not source.strip() or type(status) is not int or not 100 <= status <= 599 or type(headers) is not dict or any(type(k) is not str or type(v) is not str or k.lower() in ('authorization','proxy-authorization','cookie','set-cookie') for k,v in headers.items()):
                raise ValueError('invalid original observation reference, status or noncredential headers')
            schema, selector = response_spec(op,status)
            body = observation.get('body',MISSING)
            valid = schema is not None and (validates(schema['bodyValidator'],body) if schema['actualBodyRequired'] and body is not MISSING else not schema['actualBodyRequired'] and (body is MISSING or body is None))
            cancelled = task['phase'] == 'cancel-requested-reconciliation'
            if valid and 200 <= status < 300:
                next_phase = 'observed-success'
            elif op['actualPotentialMutation']:
                next_phase = 'needs-reconciliation'
            elif valid and status in (408,425,429,500,502,503,504):
                next_phase = 'read-retry-eligible'
                try:
                    task['eligibleAfter'] = retry_after(headers,time.time())
                except (ValueError,TypeError,OverflowError) as error:
                    next_phase = 'read-retry-time-unresolved'
                    task['actualOriginalRetryTimingUnresolved'] = str(error)
            else:
                next_phase = 'observed-failure-or-unresolved-response'
            if cancelled:
                next_phase = 'cancelled-after-observation' if valid and 200 <= status < 300 else 'cancel-requested-reconciliation'
            task.update({'phase':next_phase,'observation':copy.deepcopy(observation),'responseSelector':selector,'actualTypedObservationMatched':valid,'actualExternalEffectIndependentlyVerified':False,'actualCancellationOfRemoteEffectEstablished':False})
            return {'ticket':ticket,'observationDigest':pin(observation),'actualTypedObservationMatched':valid,'actualExternalEffectIndependentlyVerified':False}
        return self._event(ident,revision,operation,'record-correlated-unverified-observation',apply)

    def cancel(self, ident, revision, operation):
        def apply(run, op, task):
            if task['phase'] in ('observed-success','cancelled','cancelled-after-observation','observed-failure-or-unresolved-response'):
                raise ValueError('original operation already has a retained terminal observation')
            if task['phase'] in ('awaiting-observation','needs-reconciliation','cancel-requested-reconciliation') or task['attempt'] and task['phase'] == 'read-retry-eligible':
                task['phase'] = 'cancel-requested-reconciliation'
            else:
                task['phase'] = 'cancelled'
            task['actualCancellationOfRemoteEffectEstablished'] = False
            return {'actualRemoteCancellationEstablished':False}
        return self._event(ident,revision,operation,'cancel-local-intent-no-remote-effect-claim',apply)

    def local_result_input(self, ident):
        run = self.inspect(ident)
        if any(t['phase'] != 'observed-success' for t in run['tasks'].values()):
            raise ValueError('original service observations not all available')
        public = copy.deepcopy(run['public'])
        for binding in PLAN['actualOriginalSourceResponseBindings']:
            if not binding['actualAutomaticBindingAdmitted']:
                raise ValueError('competing original response-to-source input bindings')
            choices = [r for r in binding['actualCompetingSourceResponseBindings'] if run['tasks'][r['producerOperation']]['responseSelector'] == r['statusSelector']]
            if len(choices) != 1:
                raise ValueError('source response projection not valid for actual reported status')
            producer = choices[0]
            task = run['tasks'][producer['producerOperation']]
            value = _get(task['observation'].get('body'),producer['path'])
            if value is MISSING or not shape(binding['targetShape'],value):
                raise ValueError('original source response projection absent or mismatched')
            _assign(public,binding['targetOriginalInputPath'],value)
        if not shape(PLAN['actualOriginalPublicInputShape'],public):
            raise ValueError('actual original local source computation input remains incomplete')
        return public

    def compute_local_candidate(self, ident):
        # Explicit caller-only pure local computation from the supplied
        # observations. Never represents the remote actions as verified.
        from system import run
        return {'result':run(self.local_result_input(ident)), 'actualInputObservationSource':'externally supplied, not independently authenticated', 'actualExternalEffectIndependentlyVerified':False, 'actualWholeOriginalObjectiveFulfilled':False}
