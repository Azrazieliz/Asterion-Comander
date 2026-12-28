"""Generated relational persistence over the frozen native transaction engine.
Only an explicitly supplied local path is opened by the generated host.
"""
import json
import sqlite3
from pathlib import Path
from interfaces import shape


def encode(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(',', ':'), sort_keys=True)


def decode(text):
    return json.loads(text)


def quoted(name):
    return '"' + name.replace('"', '""') + '"'


def _schema(connection, create):
    existing = {row[0] for row in connection.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")}
    if 'asterion_meta' not in existing:
        if existing:
            raise ValueError('Selected database contains unrelated tables; use a new application state database')
        if not create:
            return False
        for statement in DDL:
            connection.execute(statement)
        return True
    if not set(TABLE_NAMES).issubset(existing):
        raise ValueError('Stored relational application schema is incomplete')
    meta = connection.execute('SELECT schema_pin FROM asterion_meta WHERE singleton=1').fetchone()
    if meta is not None and meta[0] != SCHEMA_PIN:
        raise ValueError('Stored database belongs to a different original application schema')
    return True


def _load(connection, initial):
    meta = connection.execute('SELECT schema_pin, revision FROM asterion_meta WHERE singleton=1').fetchone()
    if meta is None:
        if not shape(STATE_SHAPE, initial):
            raise ValueError('Explicit typed initial state required')
        return initial
    if meta[0] != SCHEMA_PIN:
        raise ValueError('Stored database schema identity changed')
    data = {}
    for entity, spec in ENTITIES.items():
        columns = ','.join(quoted(spec['columns'][name]) for name in spec['fields'])
        query = 'SELECT ' + columns + ' FROM ' + quoted(spec['table']) + ' ORDER BY "__ordinal"'
        data[entity] = [{name:decode(value) for name, value in zip(spec['fields'], row)} for row in connection.execute(query)]
    receipts = [decode(row[0]) for row in connection.execute('SELECT payload FROM asterion_receipt ORDER BY ordinal')]
    state = {'data':data, 'revision':meta[1], 'receipts':receipts}
    if not shape(STATE_SHAPE, state):
        raise ValueError('Stored source-defined entity state is invalid')
    return state


def read_state(path, initial):
    target = Path(path).resolve()
    if not target.exists():
        return initial
    with sqlite3.connect(target.as_uri() + '?mode=ro', uri=True) as connection:
        # A concurrent commit is observed as an atomic snapshot, including
        # every entity table and the exact corresponding receipt revision.
        connection.execute('BEGIN')
        if not _schema(connection, False):
            return initial
        return _load(connection, initial)


def _upsert_state(connection, previous, current, initialize=False):
    if not shape(STATE_SHAPE, current):
        raise ValueError('Generated coordinator returned an invalid state interface')
    if not initialize and (current['revision'] != previous['revision'] + 1 or current['receipts'][:-1] != previous['receipts']):
        raise ValueError('Generated coordinator violated atomic revision or receipt retention')
    for entity, spec in ENTITIES.items():
        table = quoted(spec['table'])
        names = spec['fields']
        column_names = [quoted(spec['columns'][name]) for name in names]
        key_column = quoted(spec['columns'][spec['key']])
        retained = {encode(row[spec['key']]) for row in current['data'][entity]}
        existing = {row[0] for row in connection.execute('SELECT '+key_column+' FROM '+table)}
        for removed in existing - retained:
            connection.execute('DELETE FROM '+table+' WHERE '+key_column+'=?', (removed,))
        # Ordinal preserves the original state carrier's collection order;
        # the independently selected persistent key is the sole identity.
        columns = ['"__ordinal"'] + column_names
        changed = ['"__ordinal"'] + [quoted(spec['columns'][name]) for name in names if name != spec['key']]
        insert = ('INSERT INTO '+table+' ('+','.join(columns)+') VALUES ('+','.join('?' for _ in columns)+') '
                  +'ON CONFLICT ('+key_column+') DO UPDATE SET '+','.join(col+'=excluded.'+col for col in changed))
        for ordinal, row in enumerate(current['data'][entity]):
            connection.execute(insert, (ordinal, *(encode(row[name]) for name in names)))
    prior_count = 0 if initialize else len(previous['receipts'])
    for ordinal, receipt in enumerate(current['receipts'][prior_count:], prior_count):
        connection.execute('INSERT INTO asterion_receipt (ordinal, command_id, payload) VALUES (?, ?, ?)',
                           (ordinal, receipt['id'], encode(receipt)))
    connection.execute('INSERT INTO asterion_meta (singleton, schema_pin, revision) VALUES (1, ?, ?) '
                       'ON CONFLICT(singleton) DO UPDATE SET revision=excluded.revision',
                       (SCHEMA_PIN, current['revision']))


def step(path, data, run, state_field):
    if not path or state_field != 'state':
        raise ValueError('Explicit relational application state path required')
    connection = sqlite3.connect(path, isolation_level=None)
    try:
        connection.execute('PRAGMA foreign_keys=ON')
        connection.execute('BEGIN IMMEDIATE')
        _schema(connection, True)
        initialized = connection.execute('SELECT 1 FROM asterion_meta WHERE singleton=1').fetchone() is not None
        previous = _load(connection, data.get(state_field))
        actual = dict(data)
        actual[state_field] = previous
        output = run(actual)
        current = output[state_field]
        if output['status'] == 'committed':
            if current['revision'] != previous['revision']+1 or current['receipts'][:-1] != previous['receipts']:
                raise ValueError('Generated source command violated its persistent receipt contract')
            _upsert_state(connection, previous, current, initialize=not initialized)
            connection.commit()
        else:
            if current != previous:
                raise ValueError('Rejected or replayed command attempted to change original state')
            connection.rollback()
        return output
    except BaseException:
        if connection.in_transaction:
            connection.rollback()
        raise
    finally:
        connection.close()
