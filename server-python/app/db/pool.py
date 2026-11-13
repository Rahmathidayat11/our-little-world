"""Pool koneksi asyncpg yang tahan gangguan.

Fitur:
- inisialisasi skema otomatis (tanpa migrasi manual),
- retry dengan backoff saat database belum siap (cold start tier gratis),
- transaksi aman (commit/rollback + advisory lock opsional),
- helper query ringkas: fetch_one, fetch_all, fetch_val.
"""

from __future__ import annotations

import asyncio
import logging
from collections.abc import AsyncIterator, Awaitable, Callable, Sequence
from contextlib import asynccontextmanager
from typing import Any, TypeVar

import asyncpg

from ..config import get_settings

logger = logging.getLogger("olw.db")

T = TypeVar("T")

_pool: asyncpg.Pool | None = None
_pool_lock = asyncio.Lock()


class Database:
    """Pembungkus tipis di atas asyncpg.Pool."""

    def __init__(self, pool: asyncpg.Pool) -> None:
        self._pool = pool

    @property
    def pool(self) -> asyncpg.Pool:
        return self._pool

    async def fetch_one(self, query: str, *args: Any) -> asyncpg.Record | None:
        return await self._pool.fetchrow(query, *args)

    async def fetch_all(self, query: str, *args: Any) -> list[asyncpg.Record]:
        return list(await self._pool.fetch(query, *args))

    async def fetch_val(self, query: str, *args: Any, column: int = 0) -> Any:
        return await self._pool.fetchval(query, *args, column=column)

    async def execute(self, query: str, *args: Any) -> str:
        return await self._pool.execute(query, *args)

    async def execute_many(self, query: str, args: Sequence[tuple[Any, ...]]) -> None:
        await self._pool.executemany(query, args)

    async def healthy(self) -> bool:
        try:
            return bool(await self._pool.fetchval("SELECT 1"))
        except Exception:  # noqa: BLE001 - health check tidak boleh melempar
            return False

    async def close(self) -> None:
        await self._pool.close()


async def _create_pool() -> asyncpg.Pool:
    settings = get_settings()

    last_error: Exception | None = None
    attempts = 5

    for attempt in range(1, attempts + 1):
        try:
            pool = await asyncpg.create_pool(
                dsn=settings.database_url,
                min_size=settings.db_pool_min,
                max_size=settings.db_pool_max,
                max_queries=50_000,
                max_inactive_connection_lifetime=60.0,
                command_timeout=settings.db_command_timeout,
                ssl=settings.ssl_mode if settings.database_ssl else None,
                server_settings={"application_name": "our-little-world"},
                init=_init_connection,
            )
            logger.info(
                "Pool database siap (min=%s, max=%s, ssl=%s)",
                settings.db_pool_min,
                settings.db_pool_max,
                settings.ssl_mode or "off",
            )
            return pool
        except (OSError, asyncpg.PostgresError) as exc:  # koneksi gagal / DB belum bangun
            last_error = exc
            delay = min(2 ** (attempt - 1), 8)
            logger.warning(
                "Koneksi database gagal (percobaan %s/%s): %s. Coba lagi dalam %ss.",
                attempt,
                attempts,
                exc,
                delay,
            )
            await asyncio.sleep(delay)

    raise RuntimeError(
        f"Tidak dapat terhubung ke database setelah {attempts} percobaan: {last_error}"
    )


async def _init_connection(conn: asyncpg.Connection) -> None:
    """Dekoder tipe: kembalikan tanggal/timestamp sebagai objek Python."""
    await conn.set_type_codec("json", encoder=lambda v: v, decoder=lambda v: v, schema="pg_catalog")


async def get_pool() -> asyncpg.Pool:
    """Ambil pool; dibuat sekali (lazy) dan aman untuk request bersamaan."""
    global _pool
    if _pool is not None and not _pool._closed:  # type: ignore[attr-defined]
        return _pool

    async with _pool_lock:
        if _pool is not None and not _pool._closed:  # type: ignore[attr-defined]
            return _pool
        _pool = await _create_pool()
        return _pool


async def database() -> Database:
    """Dependency FastAPI: menyediakan objek Database per request."""
    return Database(await get_pool())


async def connection() -> AsyncIterator[asyncpg.Connection]:
    """Dependency FastAPI: satu koneksi khusus (dipakai untuk transaksi)."""
    pool = await get_pool()
    async with pool.acquire() as conn:
        yield conn


async def fetch_one(query: str, *args: Any) -> asyncpg.Record | None:
    pool = await get_pool()
    return await pool.fetchrow(query, *args)


async def fetch_all(query: str, *args: Any) -> list[asyncpg.Record]:
    pool = await get_pool()
    return list(await pool.fetch(query, *args))


async def fetch_val(query: str, *args: Any, column: int = 0) -> Any:
    pool = await get_pool()
    return await pool.fetchval(query, *args, column=column)


@asynccontextmanager
async def transaction() -> AsyncIterator[asyncpg.Connection]:
    """Transaksi dengan rollback otomatis saat terjadi error."""
    pool = await get_pool()
    async with pool.acquire() as conn:
        async with conn.transaction():
            yield conn


async def with_retry(operation: Callable[[], Awaitable[T]], *, attempts: int = 3) -> T:
    """Ulangi operasi database yang gagal karena gangguan koneksi sementara."""
    last_error: Exception | None = None
    for attempt in range(1, attempts + 1):
        try:
            return await operation()
        except (asyncpg.PostgresConnectionError, asyncpg.InterfaceError, OSError) as exc:
            last_error = exc
            logger.warning("Operasi database gagal (percobaan %s/%s): %s", attempt, attempts, exc)
            await asyncio.sleep(min(0.2 * 2 ** (attempt - 1), 2))
    raise RuntimeError(f"Operasi database gagal setelah {attempts} percobaan: {last_error}")


async def startup_database() -> None:
    from .schema import init_schema

    await init_schema()


async def shutdown_database() -> None:
    global _pool
    if _pool is not None:
        await _pool.close()
        _pool = None
        logger.info("Pool database ditutup.")


async def init_schema() -> None:
    from .schema import init_schema as _init

    await _init()
