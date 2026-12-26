"""Exact original source-bound GET and response projection.
No network call happens until a user-authorized immutable job is executed."""
from __future__ import annotations
import copy, json, ssl, urllib.parse, urllib.request, urllib.error
from pathlib import Path
from interfaces import shape
PLAN = json.loads((Path(__file__).parent / "effect-plan.json").read_text(encoding="utf-8"))
NETWORK = PLAN["network"]
MAX_RESPONSE = 2 * 1024 * 1024

class EffectError(Exception):
    def __init__(self, message, transient=False):
        super().__init__(message)
        self.transient = transient

def pointer(value, path):
    if path == "":
        return value
    if not path.startswith("/"):
        raise EffectError("invalid original value path")
    for raw in path[1:].split("/"):
        part = raw.replace("~1", "/").replace("~0", "~")
        if isinstance(value, dict) and part in value:
            value = value[part]
        elif isinstance(value, list) and part.isdigit() and str(int(part)) == part:
            try: value = value[int(part)]
            except IndexError as e: raise EffectError("source value missing") from e
        else:
            raise EffectError("source value missing")
    return value

def matches(spec, value):
    k = spec["kind"]
    if k == "record":
        return isinstance(value, dict) and (spec.get("additional", False) or set(value) == set(spec["fields"])) and all(n in value and matches(s, value[n]) for n,s in spec["fields"].items())
    if k == "array":
        return isinstance(value, list) and len(value) <= 4096 and all(matches(spec["items"], x) for x in value)
    if not shape(spec, value):
        return False
    if k in ("integer", "number"):
        return ("minimum" not in spec or value >= spec["minimum"]) and ("maximum" not in spec or value <= spec["maximum"])
    return True

def project(value, spec):
    k = spec["kind"]
    if k == "record":
        if not isinstance(value, dict) or not all(n in value for n in spec["fields"]):
            raise EffectError("source response record field missing")
        value = {n: project(value[n], s) for n,s in spec["fields"].items()}
    elif k == "array":
        if not isinstance(value, list) or len(value) > 4096:
            raise EffectError("source response collection extent")
        value = [project(x, spec["items"]) for x in value]
    if not matches(spec, value):
        raise EffectError("source response projection type mismatch")
    return value

def bind(value, path, replacement):
    result = copy.deepcopy(value)
    if not path.startswith("/"):
        raise EffectError("source response binding must name an input field")
    parts = [p.replace("~1", "/").replace("~0", "~") for p in path[1:].split("/")]
    at = result
    for part in parts[:-1]:
        child = at.setdefault(part, {})
        if not isinstance(child, dict):
            raise EffectError("source response parent is not a record")
        at = child
    if parts[-1] in at:
        raise EffectError("source response input cannot be overridden")
    at[parts[-1]] = replacement
    return result

def scalar(value):
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, str) or type(value) is int:
        return str(value)
    raise EffectError("original service parameter is not an admitted scalar")

def build_request(input_value):
    if PLAN.get("complete") is not True or PLAN.get("networkExecutionAuthorized") is not False or NETWORK.get("method") != "GET" or NETWORK.get("readOnlyContractMethod") is not True:
        raise EffectError("unqualified source effect plan")
    base = NETWORK["originalServiceBaseUrl"]
    origin = urllib.parse.urlsplit(base)
    if origin.scheme != "https" or origin.netloc != NETWORK["approvedOrigin"] or origin.username is not None or origin.password is not None or origin.query or origin.fragment:
        raise EffectError("source-approved HTTPS origin changed")
    path = NETWORK["originalPathTemplate"]
    query = []
    encode = lambda x: urllib.parse.quote(x, safe="-._~")
    for param in NETWORK["requestParameterBindings"]:
        val = pointer(input_value, param["originalInputField"])
        if not matches(param["schema"], val):
            raise EffectError("source-approved request parameter type mismatch")
        if param["location"] == "path":
            path = path.replace("{" + param["name"] + "}", encode(scalar(val)))
        elif param["location"] == "query":
            query.append(encode(param["name"]) + "=" + encode(scalar(val)))
        else:
            raise EffectError("unadmitted source parameter location")
    if not path.startswith("/") or any(x in path for x in ("..", "{", "}")):
        raise EffectError("source request path unresolved")
    url = base.rstrip("/") + path + ("?" + "&".join(query) if query else "")
    target = urllib.parse.urlsplit(url)
    if target.scheme != "https" or target.netloc != origin.netloc or target.username is not None or target.fragment:
        raise EffectError("request would leave reviewed origin")
    return {"method":"GET", "url":url}

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None

def fetch(request):
    """Call only from an explicitly authorized worker using a bound request."""
    if request.get("method") != "GET":
        raise EffectError("source contract only admits GET")
    dest = urllib.parse.urlsplit(request.get("url", ""))
    if dest.scheme != "https" or dest.netloc != NETWORK["approvedOrigin"] or dest.username is not None or dest.fragment:
        raise EffectError("unreviewed HTTPS destination")
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect(), urllib.request.HTTPSHandler(context=ssl.create_default_context()))
    req = urllib.request.Request(request["url"], headers={"Accept":"application/json","Cache-Control":"no-cache"}, method="GET")
    try:
        with opener.open(req, timeout=20) as response:
            if response.status != 200 or response.headers.get_content_type() != "application/json":
                raise EffectError("source service did not return approved JSON response")
            raw = response.read(MAX_RESPONSE + 1)
            if len(raw) > MAX_RESPONSE:
                raise EffectError("source response too large")
            return json.loads(raw.decode("utf-8"), parse_constant=lambda x: (_ for _ in ()).throw(ValueError("nonfinite JSON")))
    except urllib.error.HTTPError as e:
        raise EffectError("source service HTTP " + str(e.code), e.code in (408, 429) or 500 <= e.code < 600) from e
    except (TimeoutError, urllib.error.URLError) as e:
        raise EffectError("source service unavailable", True) from e
    except (ValueError, UnicodeError) as e:
        raise EffectError("source response invalid JSON") from e

def resolve(input_value, service_response):
    payload = project(pointer(service_response, NETWORK["responseValuePath"]), NETWORK["targetInputProjection"])
    return bind(input_value, NETWORK["targetOriginalInputField"], payload)

def next_state(state, event):
    for edge in PLAN["lifecycle"]["transitionGraph"]:
        if edge["state"] == state and edge["event"] == event:
            return edge["nextState"]
    return state
