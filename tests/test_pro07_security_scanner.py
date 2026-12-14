import hashlib
import os
import struct
import sys
import zipfile
from pathlib import Path
from types import SimpleNamespace

import pytest
from asterion_remote import security_scanner as s


def digest(data):
    return hashlib.sha256(data).hexdigest()


def test_quarantine_roundtrip_and_interruption(tmp_path, monkeypatch):
    source=tmp_path/'original.txt';source.write_bytes(b'original')
    q=s.quarantine(source,tmp_path,digest(b'original'))
    assert not source.exists()
    original=s._write_meta
    def interrupted(path,entry):
        if entry['state']=='restored':raise OSError('simulated interruption')
        original(path,entry)
    monkeypatch.setattr(s,'_write_meta',interrupted)
    with pytest.raises(OSError):s.restore(q['id'],tmp_path)
    assert source.read_bytes()==b'original'
    monkeypatch.setattr(s,'_write_meta',original)
    assert s.restore(q['id'],tmp_path)['state']=='restored'
    assert s.restore(q['id'],tmp_path)['ok']
    assert not (tmp_path/'quarantine'/f"{q['id']}.blob").exists()


def test_restore_destination_is_pinned_before_interruption(tmp_path,monkeypatch):
    source=tmp_path/'source';source.write_bytes(b'abc')
    q=s.quarantine(source,tmp_path,digest(b'abc'))
    dest=tmp_path/'destination';other=tmp_path/'other'
    original=s._write_meta
    def interrupted(path,entry):
        if entry['state']=='restored':raise OSError('simulated interruption')
        original(path,entry)
    monkeypatch.setattr(s,'_write_meta',interrupted)
    with pytest.raises(OSError):s.restore(q['id'],tmp_path,dest)
    monkeypatch.setattr(s,'_write_meta',original)
    with pytest.raises(ValueError,match='restore_destination_changed'):
        s.restore(q['id'],tmp_path,other)
    assert not other.exists()
    assert s.restore(q['id'],tmp_path,dest)['ok']
    other.write_bytes(b'abc')
    with pytest.raises(ValueError,match='restore_destination_changed'):
        s.restore(q['id'],tmp_path,other)


def test_interrupted_move_can_only_restore_original_while_it_exists(tmp_path,monkeypatch):
    source=tmp_path/'original';source.write_bytes(b'abc')
    original=Path.unlink
    def interrupted(self,*args,**kwargs):
        if self==source:raise OSError('simulated interruption')
        return original(self,*args,**kwargs)
    with monkeypatch.context() as m:
        m.setattr(Path,'unlink',interrupted)
        with pytest.raises(OSError):s.quarantine(source,tmp_path,digest(b'abc'))
    q=s.inventory(tmp_path)['items'][0]
    assert q['state']=='move_interrupted_source_retained'
    with pytest.raises(ValueError,match='interrupted_move_original_requires_review'):
        s.restore(q['id'],tmp_path,tmp_path/'other')
    assert s.restore(q['id'],tmp_path)['ok']
    assert source.read_bytes()==b'abc'


def test_receipt_collision_preserves_receipt(tmp_path,monkeypatch):
    source=tmp_path/'source';source.write_bytes(b'abc')
    root=s._vault(tmp_path);token='a'*32;receipt=root/(token+'.json')
    receipt.write_text('existing evidence')
    monkeypatch.setattr(s.uuid,'uuid4',lambda:SimpleNamespace(hex=token))
    with pytest.raises(FileExistsError):s.quarantine(source,tmp_path,digest(b'abc'))
    assert receipt.read_text()=='existing evidence'
    assert source.read_bytes()==b'abc'
    assert s.inventory(tmp_path)['unreadable_in_page']==1


def test_archive_checks_without_extraction(tmp_path):
    source=tmp_path/'archive.zip'
    with zipfile.ZipFile(source,'w') as archive:
        for name in ['../bad','A.txt','a.TXT','report:stream','CON','inner.zip']:
            archive.writestr(name,b'x')
    result=s.scan(source,level='deep',antivirus='')
    assert result['verdict']=='suspicious'
    assert result['archive']['entries_inspected']==6
    assert {'archive_path_traversal','archive_ambiguous_member_name','archive_unsafe_windows_name',
            'nested_archive_not_inspected'}<=set(result['findings'])
    assert result['safe_guarantee'] is False


def test_directory_budget_before_zipfile_constructor(tmp_path,monkeypatch):
    source=tmp_path/'archive.zip'
    with zipfile.ZipFile(source,'w') as archive:archive.writestr('abc','abc')
    monkeypatch.setattr(s,'_MAX_DIRECTORY',1)
    def forbidden(*args,**kwargs):raise AssertionError('unbounded ZIP index constructed')
    monkeypatch.setattr(s.zipfile,'ZipFile',forbidden)
    result=s.scan(source,level='deep',antivirus='')
    assert 'archive_directory_exceeds_limit' in result['findings']


def test_antivirus_receives_original_bytes_and_detects_replacement(tmp_path,monkeypatch):
    source=tmp_path/'source.txt';source.write_bytes(b'original')
    def engine(args,**kwargs):
        assert args[-1]=='-'
        assert kwargs['stdin'].read()==b'original'
        replacement=tmp_path/'new';replacement.write_bytes(b'replacement');replacement.replace(source)
        return SimpleNamespace(returncode=0)
    monkeypatch.setattr(s.subprocess,'run',engine)
    result=s.scan(source,level='standard',antivirus='fixture-engine')
    assert result['ok'] is False
    assert result['reason']=='file_changed_during_scan'


def test_real_subprocess_reads_from_start(tmp_path,monkeypatch):
    source=tmp_path/'source.txt';data=b'x'*8193;source.write_bytes(data)
    original=s.subprocess.run
    def engine(args,**kwargs):
        return original([sys.executable,'-c',
            'import sys; sys.exit(0 if sys.stdin.buffer.read()==b"x"*8193 else 2)'],**kwargs)
    monkeypatch.setattr(s.subprocess,'run',engine)
    result=s.scan(source,level='standard',antivirus='fixture-engine')
    assert result['antivirus']=='scanned_no_signature'
    assert result['file_sha256']==digest(data)
    assert result['safe_guarantee'] is False


def test_hash_stream_budget(tmp_path):
    source=tmp_path/'file';source.write_bytes(b'abc')
    with source.open('rb') as handle:
        with pytest.raises(ValueError,match='file_too_large_for_safe_scan'):s._digest(handle,2)


def test_restore_refuses_unrelated_destination_and_hardlinks(tmp_path):
    source=tmp_path/'source';source.write_bytes(b'abc')
    alias=tmp_path/'alias';os.link(source,alias)
    with pytest.raises(ValueError,match='source_has_multiple_hardlinks'):
        s.quarantine(source,tmp_path,digest(b'abc'))
    alias.unlink();q=s.quarantine(source,tmp_path,digest(b'abc'))
    source.write_bytes(b'new')
    with pytest.raises(FileExistsError):s.restore(q['id'],tmp_path)
    assert source.read_bytes()==b'new'
