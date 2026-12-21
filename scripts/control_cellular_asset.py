"""Preserve only the existing owner's public cellular endpoint in a private APK stage."""
import base64
import ipaddress
import json
from pathlib import Path
import re
import ssl

CELLULAR_ASSET = "assets/control-cellular-endpoint.json"
MAX_CONFIG = 16384


def _unique(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError("Duplicate cellular configuration field")
        result[key] = value
    return result


def read_cellular_asset(path):
    path = Path(path)
    if path.name != Path(CELLULAR_ASSET).name or path.is_symlink() or not path.is_file():
        raise ValueError("Original private owner cellular endpoint asset is missing")
    with path.open("rb") as stream:
        raw = stream.read(MAX_CONFIG + 1)
    if len(raw) > MAX_CONFIG:
        raise ValueError("Oversized cellular endpoint asset")
    try:
        config = json.loads(raw, object_pairs_hook=_unique)
        version, port = config["version"], config["port"]
        if type(version) is not int or type(port) is not int or port != 8996:
            raise ValueError()
        if type(config.get("allow_ipv4", False)) is not bool:
            raise ValueError()
        host_field = {1: "ipv6", 2: "hostname"}[version]
        # Never put the Windows-only bind address, arbitrary keys, or the
        # server private key into the APK.
        if set(config) - {"version", "port", host_field, "certificate_der_b64", "allow_ipv4"}:
            raise ValueError()
        host = config[host_field]
        if not isinstance(host, str):
            raise ValueError()
        if version == 1:
            if config.get("allow_ipv4", False) or not re.fullmatch(r"[a-fA-F0-9:]{1,45}", host):
                raise ValueError()
            addr = ipaddress.IPv6Address(host)
            if not addr.is_global or addr not in ipaddress.IPv6Network("2000::/3"):
                raise ValueError()
        else:
            labels = host.lower().split(".")
            if (len(host) > 253 or len(labels) < 2 or not re.fullmatch("[a-z]+", labels[-1])
                    or not all(re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", label)
                               for label in labels)):
                raise ValueError()
        encoded = base64.b64decode(config["certificate_der_b64"], validate=True)
        if not 1 <= len(encoded) <= 8192:
            raise ValueError()
        # Parse a public DER certificate using the platform TLS library.
        # Android still performs its existing matching, expiry, and pin validation.
        ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT).load_verify_locations(cadata=encoded)
    except (TypeError, KeyError, ValueError, UnicodeError, ssl.SSLError):
        # Never emit the private hostname, IP, or pin in a packaging log.
        raise ValueError("Invalid original owner cellular endpoint asset") from None
    return raw
