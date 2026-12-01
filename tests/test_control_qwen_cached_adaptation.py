import pytest
from scripts.control_qwen_cached_adaptation import localized, splice, project_split, digest, parse_response, ast_equal

@pytest.mark.parametrize("old,new",[("def f():\n    return 0\n","def f():\n    return 1\n"),("a=1\nb=2\n","a=1\nx=3\nb=2\n"),("a=1\nx=3\nb=2\n","a=1\nb=2\n")])
def test_localized_exact(old,new):
    item=localized({"input":old,"target":new})
    assert splice(item,item["replacement"])==new
    with pytest.raises(ValueError):
        splice(item,item["old"])

def test_project_isolation():
    row={"project":"p","split":"train","input":"a=1","target":"a=2","before_region_sha256":digest(b"a=1"),"after_region_sha256":digest(b"a=2"),"licenses":[{"kind":"MIT"},{"kind":"MIT"}]}
    assert project_split([row])=={"p":"train"}
    with pytest.raises(ValueError):
        project_split([row,{**row,"split":"holdout"}])

def test_native_response():
    assert parse_response('{"replacement":"a=1"}')=="a=1"
    with pytest.raises(ValueError):
        parse_response('{"replacement":"a","replacement":"b"}')
    assert ast_equal("a=1","a = 1")
    assert not ast_equal("a=1","a=2")
