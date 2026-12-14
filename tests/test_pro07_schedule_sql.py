"""Exercise the production schedule schema against host SQLite.

This verifies actual index/query/transaction semantics, not AndroidKeyStore,
Android SQLite integration, alarm delivery or physical-device qualification.
"""
import json
from pathlib import Path
import re
import sqlite3

import pytest

ROOT = Path(__file__).resolve().parents[1]


def schema():
    source = (ROOT / 'android/app/src/main/java/com/asterion/control/ControlAssistantMemory.java').read_text(encoding='utf-8')
    block = source.split('private static void createSchedules(SQLiteDatabase db){', 1)[1].split('interface ScheduleTransaction', 1)[0]
    return [''.join(json.loads(part) for part in re.findall(r'"(?:[^"\\]|\\.)*"', stmt))
            for stmt in re.findall(r'db\.execSQL\((.*?)\);', block, re.S)]


def open_store(path):
    db = sqlite3.connect(path)
    for stmt in schema():
        db.execute(stmt)
    db.commit()
    return db


def row(i, kind='reminder', enabled=1, active=0, due=None, parent='', waiting=0):
    return (f'{i:036x}', 1, kind, enabled, active, i * 100 if due is None else due, parent, waiting, b'nonce', b'ciphertext')


INSERT = 'INSERT INTO schedule_row(id,revision,kind,enabled,active,due,parent,waiting,nonce,payload) VALUES(?,?,?,?,?,?,?,?,?,?)'


def test_indexed_due_selection_and_keyset_paging(tmp_path):
    db = open_store(tmp_path / 'schedule.db')
    with db:
        db.executemany(INSERT, (row(i, kind='conditional' if i % 2 else 'reminder', enabled=i % 5 != 0) for i in range(1, 20001)))
        db.execute(INSERT, row(20001, kind='inference', due=1))
        db.execute(INSERT, row(20002, active=1, due=1))
    sql = "SELECT id,due FROM schedule_row WHERE kind=? AND active=0 AND enabled=1 AND due>0 AND due<=? ORDER BY due,seq LIMIT 1"
    assert db.execute(sql, ('conditional', 1000000)).fetchone() == (f'{1:036x}', 100)
    plan = ' '.join(x[3] for x in db.execute('EXPLAIN QUERY PLAN ' + sql, ('conditional', 1000000)))
    assert 'schedule_due' in plan and 'TEMP B-TREE' not in plan
    local = "SELECT id,due FROM schedule_row WHERE kind IN ('reminder','conditional') AND active=0 AND enabled=1 AND due>0 ORDER BY due,seq LIMIT 1"
    assert db.execute(local).fetchone() == (f'{1:036x}', 100)
    plan = ' '.join(x[3] for x in db.execute('EXPLAIN QUERY PLAN ' + local))
    assert 'schedule_local_due' in plan and 'TEMP B-TREE' not in plan
    cursor = count = 0
    while True:
        records = db.execute('SELECT seq,id FROM schedule_row WHERE seq>? ORDER BY seq LIMIT 73', (cursor,)).fetchall()
        if not records:
            break
        assert records[0][0] > cursor
        cursor = records[-1][0]
        count += len(records)
    assert count == 20002
    db.close()


def test_exact_revision_and_occurrence_transaction_recovery(tmp_path):
    path = tmp_path / 'schedule.db'
    db = open_store(path)
    identity = row(1)[0]
    with db:
        db.execute(INSERT, row(1))
    with db:
        assert db.execute('UPDATE schedule_row SET revision=2,enabled=0 WHERE id=? AND revision=1', (identity,)).rowcount == 1
    assert db.execute('UPDATE schedule_row SET active=1 WHERE id=? AND revision=1', (identity,)).rowcount == 0
    db.rollback()
    try:
        with db:
            db.execute('UPDATE schedule_row SET active=1,revision=3 WHERE id=? AND revision=2', (identity,))
            db.execute('INSERT INTO schedule_receipt(schedule_id,occurrence,nonce,payload) VALUES(?,?,?,?)', (identity,'occurrence-1',b'n',b'p'))
            raise InterruptedError('before commit')
    except InterruptedError:
        pass
    db.close()
    db = open_store(path)
    assert db.execute('SELECT active,revision FROM schedule_row WHERE id=?', (identity,)).fetchone() == (0, 2)
    assert db.execute('SELECT COUNT(*) FROM schedule_receipt').fetchone()[0] == 0
    with db:
        db.execute('UPDATE schedule_row SET revision=3,active=0 WHERE id=? AND revision=2', (identity,))
        db.execute('INSERT INTO schedule_receipt(schedule_id,occurrence,nonce,payload) VALUES(?,?,?,?)', (identity,'occurrence-1',b'n',b'p'))
    with pytest.raises(sqlite3.IntegrityError), db:
        db.execute('INSERT INTO schedule_receipt(schedule_id,occurrence,nonce,payload) VALUES(?,?,?,?)', (identity,'occurrence-1',b'n',b'changed'))
    assert db.execute('SELECT payload FROM schedule_receipt').fetchone()[0] == b'p'
    db.close()


def test_indexed_dependency_and_receipt_pages(tmp_path):
    db = open_store(tmp_path / 'schedule.db')
    parent = row(1)[0]
    with db:
        db.execute(INSERT, row(1))
        db.executemany(INSERT, (row(i,kind='conditional',parent=parent,waiting=1) for i in range(2, 1002)))
        db.executemany('INSERT INTO schedule_receipt(schedule_id,occurrence,nonce,payload) VALUES(?,?,?,?)',
                       ((parent, f'occurrence-{i}', b'n', b'p') for i in range(1, 1001)))
    query = 'SELECT seq,id FROM schedule_row WHERE parent=? AND waiting=1 AND seq>? ORDER BY seq LIMIT 64'
    plan = ' '.join(x[3] for x in db.execute('EXPLAIN QUERY PLAN '+query,(parent,0)))
    assert 'schedule_parent' in plan and 'TEMP B-TREE' not in plan
    count = after = 0
    with db:
        while records := db.execute(query, (parent,after)).fetchall():
            for after, identity in records:
                db.execute('UPDATE schedule_row SET waiting=0,revision=revision+1 WHERE id=? AND revision=1',(identity,))
                count += 1
    assert count == 1000
    assert db.execute('SELECT COUNT(*) FROM schedule_row WHERE waiting=1').fetchone()[0] == 0
    after = count = 0
    while records := db.execute('SELECT seq,occurrence FROM schedule_receipt WHERE schedule_id=? AND seq>? ORDER BY seq LIMIT 50',(parent,after)).fetchall():
        after = records[-1][0]
        count += len(records)
    assert count == 1000
    db.close()
