import subprocess

import pytest

from asterion_remote.repository_context import RepositoryContext


def test_repository_scope_and_source_survive_later_worktree_edits(tmp_path):
    def git(*args):
        return subprocess.check_output(["git", "-C", str(tmp_path), *args], text=True).strip()

    git("init", "-q")
    git("config", "core.autocrlf", "false")
    (tmp_path / "src").mkdir()
    (tmp_path / "docs").mkdir()
    code = tmp_path / "src/service.py"
    code.write_bytes(b'def workflow():\r\n    return "value"\r\n')
    (tmp_path / "docs/reference.md").write_text("## Owner decision\nKeep the source.\n")
    (tmp_path / "other").write_text("outside scope")
    git("add", ".")
    git("-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "Reviewed evidence")
    baseline = git("rev-parse", "HEAD")
    recorded = RepositoryContext(tmp_path, "Test", baseline, ("src", "docs"))
    first = recorded.read("src/service.py", 1, 2)
    assert first["content"].encode() == code.read_bytes()
    assert recorded.symbols("src/service.py") == [{"name": "workflow", "line": 1}]
    assert recorded.catalog()["files"]["docs/reference.md"]["category"] == "documentation"
    code.write_text("uncommitted")
    reopened = RepositoryContext(tmp_path, "Test", baseline, ("src", "docs"))
    assert reopened.read("src/service.py", 1, 2) == first
    with pytest.raises(ValueError, match="outside_reviewed"):
        reopened.read("other", 1, 1)
    with pytest.raises(ValueError, match="invalid_repository_reference"):
        reopened.read("src/../other", 1, 1)


def test_machine_callable_exact_repository_revision_and_branch(tmp_path,monkeypatch):
    from fastapi import FastAPI,HTTPException
    from fastapi.testclient import TestClient
    from asterion_remote import control_v2_routes,github_bridge
    monkeypatch.setenv("ASTERION_API_TOKEN","R"*40)
    def git(*args):
        return subprocess.check_output(["git","-C",str(tmp_path),*args],text=True).strip()
    git("init","-q");git("symbolic-ref","HEAD","refs/heads/reviewed")
    (tmp_path/"src").mkdir();(tmp_path/"docs").mkdir()
    (tmp_path/"src/service.py").write_text("def service():\n    return 42\n")
    (tmp_path/"src/other.py").write_text("def other():\n    return 1\n")
    (tmp_path/"docs/reference.md").write_text("Approved decision\n")
    (tmp_path/"private.txt").write_text("not in scope\n")
    git("add",".");git("-c","user.name=Test","-c","user.email=test@localhost","commit","-qm","reviewed")
    revision=git("rev-parse","HEAD")
    (tmp_path/"src/service.py").write_text("dirty worktree\n")
    def authorized(path):
        if path!=str(tmp_path):raise HTTPException(403,"outside approved root")
        return tmp_path
    monkeypatch.setattr(control_v2_routes,"_authorized_path",authorized)
    app=FastAPI();app.include_router(control_v2_routes.router)
    endpoint="/api/v1/v2/engineering/repository/context"
    auth={"Authorization":"Bearer "+"R"*40}
    body={"root":str(tmp_path),"project":"Fixture","revision":revision,"branch":"reviewed",
          "scopes":["src","docs"],"operation":"catalog","limit":1}
    with TestClient(app) as client:
        assert client.post(endpoint,json=body).status_code==401
        def call(**updates):
            return client.post(endpoint,headers=auth,json={**body,**updates})
        assert call(root="outside").status_code==403
        first=call().json()
        assert first["commit"]==revision and first["branch_ref"]=="refs/heads/reviewed"
        assert first["items"][0]["path"]=="docs/reference.md"
        second=call(after=first["next_cursor"]).json()
        assert second["items"][0]["path"]=="src/other.py"
        third=call(after=second["next_cursor"]).json()
        assert third["items"][0]["path"]=="src/service.py" and third["next_cursor"] is None
        result=call(operation="read",path="src/service.py",first_line=1,last_line=2).json()
        assert result["content"]=="def service():\n    return 42\n"
        assert call(operation="read",path="private.txt",first_line=1,last_line=1).status_code==422
        assert call(operation="find_symbol",symbol="service").json()["items"][0]["path"]=="src/service.py"
        monkeypatch.setattr(github_bridge,"pc",lambda route,key,method="GET",body=None,binary=False:
            client.request(method,route,headers=auth,json=body).json())
        assert github_bridge.run({"op":"pc_repository_context","params":body},"R"*40)["commit"]==revision
        git("add","src/service.py")
        git("-c","user.name=Test","-c","user.email=test@localhost","commit","-qm","new revision")
        assert call().status_code==422
        assert call(branch=None).json()["commit"]==revision
    assert (tmp_path/"src/service.py").read_text()=="dirty worktree\n"


def test_symbol_pages_continue_across_broken_source_and_multiple_same_file_declarations(tmp_path,monkeypatch):
    from asterion_remote import repository_context
    def git(*args):
        return subprocess.check_output(["git","-C",str(tmp_path),*args],text=True).strip()
    git("init","-q")
    src=tmp_path/"src";src.mkdir()
    (src/"a.py").write_text("def unsupported(:\n")
    (src/"b.py").write_text("def owned():\n    pass\n\ndef owned():\n    pass\n")
    (src/"c.c").write_text("struct owned { int member; };\n")
    git("add",".")
    git("-c","user.name=Test","-c","user.email=test@localhost","commit","-qm","reviewed")
    ctx=RepositoryContext(tmp_path,"fixture",git("rev-parse","HEAD"),("src",))
    monkeypatch.setattr(repository_context,"MAX_SYMBOL_FILES",1)
    first=ctx.find_symbol_page("owned",1)
    assert first["items"]==[] and first["unread_sources"][0]["path"]=="src/a.py"
    second=ctx.find_symbol_page("owned",1,**first["next_cursor"])
    assert second["items"][0]["line"]==1 and second["next_cursor"]["after_line"]==1
    third=ctx.find_symbol_page("owned",1,**second["next_cursor"])
    assert third["items"][0]["line"]==4 and third["next_cursor"]["after_line"]==0
    fourth=ctx.find_symbol_page("owned",1,**third["next_cursor"])
    assert fourth["items"][0]["path"]=="src/c.c" and fourth["next_cursor"] is None
