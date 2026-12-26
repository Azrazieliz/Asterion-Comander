import json
import math
import ssl
import urllib.error
import urllib.parse
import urllib.request

MAX_RESPONSE_BYTES = 2 * 1024 * 1024

def pointer(value, path: str):
    if path == "":
        return value
    if not path.startswith("/"):
        raise ValueError("invalid original projection path")
    current = value
    for part in path[1:].split("/"):
        key = part.replace("~1", "/").replace("~0", "~")
        if not isinstance(current, dict) or key not in current:
            raise ValueError("original projected field absent")
        current = current[key]
    return current

def project(value, schema):
    kind = schema["kind"]
    if kind == "record":
        if not isinstance(value, dict):
            raise ValueError("original response record required")
        return {key: project(pointer(value, "/" + key.replace("~", "~0").replace("/", "~1")), child)
                for key, child in schema["fields"].items()}
    if kind == "array":
        if not isinstance(value, list):
            raise ValueError("original response array required")
        return [project(item, schema["items"]) for item in value]
    if kind == "union":
        for candidate in schema["options"]:
            try:
                return project(value, candidate)
            except ValueError:
                pass
        raise ValueError("original response union rejected")
    if kind == "null" and value is None:
        return None
    if kind == "string" and isinstance(value, str):
        return value
    if kind == "boolean" and type(value) is bool:
        return value
    if kind == "integer" and type(value) is int and schema.get("minimum", -(2**63)) <= value <= schema.get("maximum", 2**63 - 1):
        return value
    if kind == "number" and type(value) in (int, float) and math.isfinite(value):
        return value
    raise ValueError("original source contract value type rejected")

def bind_request(stage: dict, values: dict) -> dict:
    path = stage["originalPathTemplate"]
    query = []
    for row in stage["requestParameterBindings"]:
        val = project(pointer(values, row["originalInputField"]), row["schema"])
        text = val if isinstance(val, str) else json.dumps(val, ensure_ascii=False, separators=(",", ":"))
        encoded = urllib.parse.quote(text, safe="-._~")
        if row["location"] == "path":
            path = path.replace("{" + row["name"] + "}", encoded)
        else:
            query.append(urllib.parse.quote(row["name"], safe="-._~") + "=" + encoded)
    if ".." in path or "{" in path or "}" in path:
        raise ValueError("original path template remains unresolved")
    url = stage["originalServiceBaseUrl"].rstrip("/") + path
    if query:
        url += "?" + "&".join(query)
    parsed = urllib.parse.urlsplit(url)
    if parsed.scheme != "https" or parsed.netloc != stage["approvedOrigin"] or parsed.username is not None or parsed.password is not None or parsed.fragment:
        raise ValueError("request origin differs from reviewed source contract")
    return {"method": "GET", "url": url}

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise urllib.error.HTTPError(req.full_url, code, "redirect not authorized", headers, fp)

def _unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate response JSON key")
        result[key] = value
    return result

def get_exact(stage: dict, approved_request: dict):
    """Only invoked after the local worker consumes a concrete approval."""
    if set(approved_request) != {"method", "url"} or approved_request["method"] != "GET":
        raise ValueError("approved read request required")
    parsed = urllib.parse.urlsplit(approved_request["url"])
    if parsed.scheme != "https" or parsed.netloc != stage["approvedOrigin"] or parsed.username is not None or parsed.password is not None or parsed.fragment:
        raise ValueError("approved request origin mismatch")
    # Ignore ambient HTTP proxies; use system certificate validation, no
    # credentials/cookies, no redirects and bounded response bytes.
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), urllib.request.HTTPSHandler(context=ssl.create_default_context()), NoRedirect())
    request = urllib.request.Request(approved_request["url"], method="GET", headers={"Accept": "application/json", "Accept-Encoding": "identity"})
    with opener.open(request, timeout=15) as response:
        if response.status != 200 or response.headers.get_content_type() != "application/json":
            raise ValueError("original source response status or media type rejected")
        size = response.headers.get("Content-Length")
        if size is not None and int(size) > MAX_RESPONSE_BYTES:
            raise ValueError("original service response exceeds bounded extent")
        body = response.read(MAX_RESPONSE_BYTES + 1)
        if len(body) > MAX_RESPONSE_BYTES:
            raise ValueError("original service response exceeds bounded extent")
    return json.loads(body.decode("utf-8"), object_pairs_hook=_unique_pairs, parse_constant=lambda _: (_ for _ in ()).throw(ValueError("nonfinite response number")))
