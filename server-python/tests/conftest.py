"""Konfigurasi pengujian.

Setiap sesi menguji skema pada database terpisah (`our_little_world_test`)
sehingga tidak mengganggu data pengembangan. Bila Postgres tidak tersedia
(atau URL tidak dapat dijangkau), seluruh berkas uji dilewati secara otomatis
agar tidak ada kegagalan palsu.
"""

from __future__ import annotations

import os
from pathlib import Path
from urllib.parse import urlsplit, urlunsplit

import pytest

TESTS_DIR = Path(__file__).resolve().parent
SERVER_PYTHON_DIR = TESTS_DIR.parent

# Variabel lingkungan harus siap SEBELUM `app` di-import (config dievaluasi
# saat impor dan di-cache).
os.environ.setdefault("JWT_SECRET", "test-secret-key-yang-panjang-dan-acak-0123456789")
os.environ.setdefault("NODE_ENV", "test")
os.environ.setdefault("DB_POOL_MIN", "1")
os.environ.setdefault("DB_POOL_MAX", "4")

BASE_URL = os.environ.get(
    "TEST_DATABASE_URL", "postgresql://postgres:postgres@localhost:5432/postgres"
)

TEST_DB_NAME = "our_little_world_test"


def database_url(base: str, database: str) -> str:
    """Ganti nama database pada URL tanpa membuang parameter kueri (mis. sslmode)."""
    parts = urlsplit(base)
    return urlunsplit((parts.scheme, parts.netloc, f"/{database}", parts.query, parts.fragment))


async def _postgres_available() -> bool:
    try:
        import asyncpg

        conn = await asyncpg.connect(BASE_URL, timeout=5)
        await conn.close()
        return True
    except Exception:  # noqa: BLE001 - sekadar deteksi ketersediaan
        return False


@pytest.fixture(scope="session")
def anyio_backend() -> str:
    return "asyncio"


@pytest.fixture(autouse=True)
def reset_rate_limiters() -> None:
    """Reset limiter in-memory sebelum tiap uji.

    Banyak uji melakukan login dari IP yang sama; tanpa reset, hitungan dari
    uji sebelumnya membuat uji berikutnya gagal 429.
    """
    from app.middleware.rate_limit import login_limiter, register_limiter, upload_limiter

    for limiter in (login_limiter, register_limiter, upload_limiter):
        limiter.reset()


def pytest_collection_modifyitems(config, items):  # type: ignore[no-untyped-def]
    """Lewati uji bertanda `db` bila Postgres tidak dapat dijangkau."""
    import asyncio

    try:
        available = asyncio.run(_postgres_available())
    except Exception:  # noqa: BLE001
        available = False

    if available:
        return

    skip = pytest.mark.skip(reason="PostgreSQL tidak tersedia; uji database dilewati.")
    for item in items:
        if "db" in item.keywords:
            item.add_marker(skip)
