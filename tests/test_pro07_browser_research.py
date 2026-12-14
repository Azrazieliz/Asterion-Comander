"""Focused fixtures: production URL policy, evidence offsets and bounded HTTP reads."""
import hashlib
import socket
import pytest
from fastapi import HTTPException
from asterion_remote import browser_crawler as browser

def public_dns(monkeypatch, address="8.8.8.8"):
    monkeypatch.setattr(browser.socket, "getaddrinfo", lambda *a, **k: [
        (socket.AF_INET, socket.SOCK_STREAM, 6, "", (address, 443))])

@pytest.mark.parametrize("url", [
    "https://@example.com/", "https://:pass@example.com/", "https://example.com\\\\@other.example/",
    "https://example.com/%0a?access_token=secret", "https://example.com/?X-Amz-Signature=x",
    "https://[::ffff:127.0.0.1]/", "https://[2002:7f00:1::]/",
    "https://[64:ff9b::7f00:1]/", "https://example.com/%0a?client_secret=x",
])
def test_public_url_rejects_credential_and_transition_identities(monkeypatch, url):
    public_dns(monkeypatch)
    with pytest.raises(HTTPException):
        browser.validated_public_https(url)

def test_canonical_identity_and_ipv6_host(monkeypatch):
    public_dns(monkeypatch)
    assert browser._normalized_url("HTTPS://ExAmPlE.COM.:443/a?q=One#fragment") == "https://example.com/a?q=One"
    assert browser.validated_public_https("https://ExAmPlE.COM.:443/a?q=One") == ("example.com","8.8.8.8","/a?q=One")
    assert browser._normalized_url("https://bücher.example/a") == "https://xn--bcher-kva.example/a"

def test_structured_evidence_retains_offsets_and_truncation(monkeypatch):
    public_dns(monkeypatch)
    body = (b"<html><head><title>Report</title><meta property='article:modified_time' content='updated'>"
            b"<meta property='article:published_time' content='published'>not body</head>"
            b"<body><h1>Heading</h1><p>Real <b>evidence</b></p>"
            b"<script>hidden</script><a href='https://[bad'>malformed</a>"
            b"<a href='https://user:pass@example.com/'>credential</a>"
            b"<a href='/next'>valid</a><p>" + b"x"*1500 + b"</p></body></html>")
    monkeypatch.setattr(browser, "_fetch", lambda url, limit: browser.Fetched(404,b"",{}) if url.endswith("/robots.txt")
                        else browser.Fetched(200,body,{"content-type":'text/html; charset="utf-8"'}))
    report=browser.capture_public("https://example.com/report",1000)
    assert report["text_truncated"] and report["returned_chars"]==1000
    assert report["extracted_chars"]>1000
    assert report["published_claim"]=="published" and report["modified_claim"]=="updated"
    assert "not body" not in report["text"] and "hidden" not in report["text"]
    assert report["links"]==[{"url":"https://example.com/next","label":""}]
    assert report["link_metadata_omitted"]==2
    assert report["text_sha256"]==hashlib.sha256(report["text"].encode()).hexdigest()
    assert report["content_sha256"]==hashlib.sha256(body).hexdigest()
    assert any(span["kind"]=="h1" for span in report["spans"])
    for span in report["spans"]:
        assert 0<=span["start"]<span["end"]<=1000
        assert span["sha256"]==hashlib.sha256(report["text"][span["start"]:span["end"]].encode()).hexdigest()

def test_mime_is_not_a_substring():
    with pytest.raises(HTTPException) as exc:
        browser._media_type("application/binary; comment=text/html")
    assert exc.value.status_code==415
    assert browser._media_type('Text/Plain; charset="iso-8859-1"')==("text/plain","iso8859-1")

class Response:
    def __init__(self, pairs, content, status=200):
        self.pairs=pairs
        self.content=content
        self.status=status
        self.reads=[]
    def getheaders(self):return self.pairs
    def read1(self,limit):
        self.reads.append(limit)
        result,self.content=self.content[:limit],self.content[limit:]
        return result

def fetch_fixture(monkeypatch, response, url="https://example.com/"):
    public_dns(monkeypatch)
    monkeypatch.setattr(browser,"_rate",lambda host:None)
    class Connection:
        def __init__(self,*args,**kwargs):pass
        def request(self,method,path,headers):assert "Cookie" not in headers
        def getresponse(self):return response
        def close(self):pass
    monkeypatch.setattr(browser,"_PinnedHttps",Connection)
    return browser._fetch(url,1000)

@pytest.mark.parametrize("headers",[
    [("Content-Length","10"),("Content-Length","11")],
    [("Content-Encoding","gzip")],
    [("Content-Length","1001")],
    [("Content-Length","10"),("Transfer-Encoding","chunked")],
])
def test_ambiguous_or_over_budget_body_not_read(monkeypatch,headers):
    response=Response(headers,b"0123456789")
    with pytest.raises(HTTPException):
        fetch_fixture(monkeypatch,response)
    assert not response.reads

def test_redirect_does_not_consume_unneeded_body(monkeypatch):
    response=Response([("Location","/other"),("Content-Length","900000")],b"body",302)
    assert fetch_fixture(monkeypatch,response).content==b""
    assert not response.reads

def test_truncated_and_bounded_body(monkeypatch):
    with pytest.raises(HTTPException):
        fetch_fixture(monkeypatch,Response([("Content-Length","4")],b"abc"))
    response=Response([],b"x"*1001)
    with pytest.raises(HTTPException):
        fetch_fixture(monkeypatch,response)
    assert sum(response.reads)==1001
    assert fetch_fixture(monkeypatch,Response([("Content-Length","3")],b"abc")).content==b"abc"


def test_robots_wildcards_repeated_specific_groups_and_percent_encoding():
    from asterion_remote.robots_policy import parse_policy
    policy = parse_policy(b"""User-agent: *
Disallow: /
User-agent: AsterionBrowser
Disallow: /docs/*/private$
Disallow: /safe%2Fsecret
Disallow: /caf%C3%A9
Disallow: /folder/%7Euser
User-agent: AsterionBrowser
Allow: /docs/public/private$
Crawl-delay: 2
Request-rate: 2/6
""", "AsterionBrowser")
    base="https://example.com"
    assert policy.allows(base+"/outside")
    assert not policy.allows(base+"/docs/a/b/private")
    assert policy.allows(base+"/docs/a/b/private/extra")
    assert policy.allows(base+"/docs/public/private")
    assert not policy.allows(base+"/safe%2fsecret")
    assert policy.allows(base+"/safe/secret")
    assert not policy.allows(base+"/caf\u00e9")
    assert not policy.allows(base+"/folder/~user")
    assert policy.delay_seconds==3


def test_unreadable_or_excessive_robots_policy_declines_capture(monkeypatch):
    public_dns(monkeypatch)
    for body, status in [(b"<html>login</html>", 403), (b"\xff",403),
                         (b"User-agent: *\nCrawl-delay: 60\n",429)]:
        def fetch(url, limit):
            assert url.endswith("/robots.txt")
            return browser.Fetched(200,body,{})
        monkeypatch.setattr(browser,"_fetch",fetch)
        with pytest.raises(HTTPException) as exc:
            browser.capture_public("https://example.com/a")
        assert exc.value.status_code==status


def test_rejected_source_independent_and_not_echoed(monkeypatch):
    def capture(url, limit):
        assert url=="https://example.com/a"
        return {"ok":True,"source_url":url,"text":"actual", "content_sha256":"a"*64}
    monkeypatch.setattr(browser,"capture_public",capture)
    report=browser.research_sources(["https://example.com/?token=PRIVATE_VALUE", "https://example.com/a"], ["actual"])
    assert report["captured"]==1
    assert "PRIVATE_VALUE" not in str(report)
    assert report["sources"][0]["source_url_withheld"]
    assert report["sources"][1]["citation_id"]=="S2"


def test_unicode_request_target_and_binary_codec():
    assert browser._normalized_url("https://example.com/caf\u00e9?q=\u00e9&next=%2F")=="https://example.com/caf%C3%A9?q=%C3%A9&next=%2F"
    assert browser._media_type("text/plain; charset=base64_codec")==("text/plain","utf-8")


def test_duplicate_encoding_and_non_chunked_transfer_rejected(monkeypatch):
    for headers in [[("Content-Encoding","gzip"),("Content-Encoding","identity")],
                    [("Transfer-Encoding","gzip")]]:
        response=Response(headers,b"abc")
        with pytest.raises(HTTPException):
            fetch_fixture(monkeypatch,response)
        assert response.reads==[]


def test_large_structure_keeps_complete_text_and_hashed_tail(monkeypatch):
    public_dns(monkeypatch)
    body=b"<p>a</p>"*2000
    monkeypatch.setattr(browser,"_fetch",lambda url,limit:browser.Fetched(404,b"",{}) if url.endswith("/robots.txt") else browser.Fetched(200,body,{"content-type":"text/html"}))
    report=browser.capture_public("https://example.com/large",50000)
    assert report["returned_chars"]==3999
    assert not report["text_truncated"]
    assert report["span_structure_omitted"]==1000
    assert report["source_offset_unit"]=="unicode_code_point"
    tail=report["spans"][-1]
    assert len(report["spans"])==1001 and tail["kind"]=="mixed" and tail["end"]==3999
    assert tail["sha256"]==hashlib.sha256(report["text"][tail["start"]:].encode()).hexdigest()
