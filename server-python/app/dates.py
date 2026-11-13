"""Utilitas tanggal.

Aplikasi memakai tanggal lokal (bukan UTC) supaya "hari ini" sesuai dengan
zona waktu pengguna. Zona waktu dapat diatur lewat TIMEZONE (default
Asia/Jakarta). Semua nilai tanggal di DB disimpan sebagai teks YYYY-MM-DD,
kecuali kolom `created_at`/`updated_at` yang memakai TIMESTAMPTZ.
"""

from __future__ import annotations

import os
from datetime import UTC, date, datetime, timedelta, timezone
from functools import lru_cache
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError


@lru_cache(maxsize=1)
def app_timezone() -> timezone | ZoneInfo:
    name = (os.getenv("TIMEZONE") or "Asia/Jakarta").strip()
    try:
        return ZoneInfo(name)
    except (ZoneInfoNotFoundError, ValueError):
        return timezone(timedelta(hours=7))


def now() -> datetime:
    return datetime.now(app_timezone())


def to_iso_date(value: datetime | date) -> str:
    if isinstance(value, datetime):
        value = value.astimezone(app_timezone()).date()
    return value.isoformat()


def today_iso() -> str:
    return to_iso_date(now())


def parse_iso_datetime(value: str) -> datetime:
    """Parse ISO-8601 dari klien menjadi datetime ber-zona waktu."""
    normalized = value.strip().replace("Z", "+00:00")
    parsed = datetime.fromisoformat(normalized)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=app_timezone())
    return parsed


def format_datetime_for_client(value: datetime | None) -> str | None:
    """Format timestamp seperti `Date.toISOString()` di JavaScript (UTC + Z)."""
    if value is None:
        return None
    if value.tzinfo is None:
        value = value.replace(tzinfo=UTC)
    return value.astimezone(UTC).isoformat(timespec="milliseconds").replace(
        "+00:00", "Z"
    )
