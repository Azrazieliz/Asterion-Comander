def timestamp(raw: str | None) -> str:
    value = datetime.now(timezone.utc) if raw is None else datetime.fromisoformat(raw.replace("Z", "+00:00"))
    if value.tzinfo is None:
        raise ValueError("timezone-qualified timestamp required")
    return value.astimezone(timezone.utc).isoformat(timespec="microseconds")
