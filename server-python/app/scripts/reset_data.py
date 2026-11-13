"""Menghapus seluruh isi aplikasi tetapi mempertahankan akun & kode pasangan.

Jalankan dari folder server-python:
    python -m app.scripts.reset_data            -> pratinjau
    python -m app.scripts.reset_data --confirm  -> benar-benar menghapus

Akun yang dipertahankan dapat ditentukan lewat KEEP_USERNAMES=bunga,kibou.
Bila tidak diisi, seluruh anggota pasangan paling awal dipertahankan.
"""

from __future__ import annotations

import argparse
import asyncio
import os
import sys

from ..config import configure_logging, get_settings
from ..db import shutdown_database, startup_database
from ..db.pool import get_pool, transaction

DATA_TABLES = (
    "memories",
    "letters",
    "open_when",
    "daily_answers",
    "activities",
    "important_dates",
    "surprises",
    "songs",
)


async def _accounts_to_keep() -> list[dict]:
    pool = await get_pool()
    names = [
        name.strip() for name in (os.getenv("KEEP_USERNAMES") or "").split(",") if name.strip()
    ]

    if names:
        rows = await pool.fetch(
            "SELECT id, couple_id, username FROM users WHERE username = ANY($1::text[])",
            names,
        )
        found = {row["username"] for row in rows}
        missing = [name for name in names if name not in found]
        if missing:
            raise RuntimeError(f"Akun tidak ditemukan: {', '.join(missing)}")
        return [dict(row) for row in rows]

    oldest = await pool.fetchval("SELECT id FROM couples ORDER BY id ASC LIMIT 1")
    if oldest is None:
        return []
    rows = await pool.fetch(
        "SELECT id, couple_id, username FROM users WHERE couple_id = $1 ORDER BY id ASC", oldest
    )
    return [dict(row) for row in rows]


async def _run(force: bool) -> int:
    await startup_database()

    kept = await _accounts_to_keep()
    if not kept:
        print("Tidak ada akun yang bisa dipertahankan. Penghapusan dibatalkan.")
        return 1

    pool = await get_pool()
    kept_user_ids = [account["id"] for account in kept]
    kept_couple_ids = sorted({account["couple_id"] for account in kept if account["couple_id"]})
    codes = [
        row["code"]
        for row in await pool.fetch(
            "SELECT code FROM couples WHERE id = ANY($1::int[])", kept_couple_ids
        )
    ]

    data_rows = 0
    for table in DATA_TABLES:
        data_rows += int(await pool.fetchval(f"SELECT COUNT(*)::int FROM {table}"))  # noqa: S608

    print("Akun yang dipertahankan:")
    for account in kept:
        print(f"  - {account['username']} (id {account['id']}, pasangan {account['couple_id']})")
    print("Kode pasangan tetap:", ", ".join(codes) or "-")
    print(
        "Rencana penghapusan:",
        {
            "akun dihapus": int(
                await pool.fetchval(
                    "SELECT COUNT(*)::int FROM users WHERE id <> ALL($1::int[])", kept_user_ids
                )
            ),
            "pasangan dihapus": int(
                await pool.fetchval(
                    "SELECT COUNT(*)::int FROM couples WHERE id <> ALL($1::int[])",
                    kept_couple_ids,
                )
            ),
            "baris data dihapus": data_rows,
            "pertanyaan harian dihapus": int(
                await pool.fetchval("SELECT COUNT(*)::int FROM daily_questions")
            ),
        },
    )

    if not force:
        print("\nIni baru pratinjau. Tambahkan --confirm untuk benar-benar menghapus.")
        return 0

    async with transaction() as conn:
        await conn.execute("DELETE FROM users WHERE id <> ALL($1::int[])", kept_user_ids)
        await conn.execute("DELETE FROM couples WHERE id <> ALL($1::int[])", kept_couple_ids)

        for table in DATA_TABLES:
            await conn.execute(f"DELETE FROM {table}")  # noqa: S608
        await conn.execute("DELETE FROM daily_questions")

        for table in (*DATA_TABLES, "daily_questions"):
            await conn.execute(f"ALTER SEQUENCE IF EXISTS {table}_id_seq RESTART WITH 1")  # noqa: S608

    print("\nSelesai. Sisa isi database:")
    print("  users:", await pool.fetchval("SELECT COUNT(*)::int FROM users"))
    print("  couples:", await pool.fetchval("SELECT COUNT(*)::int FROM couples"))
    for table in DATA_TABLES:
        print(f"  {table}:", await pool.fetchval(f"SELECT COUNT(*)::int FROM {table}"))  # noqa: S608
    print("  daily_questions:", await pool.fetchval("SELECT COUNT(*)::int FROM daily_questions"))
    return 0


def main() -> int:
    configure_logging(get_settings().log_level)

    parser = argparse.ArgumentParser(description="Kosongkan data aplikasi.")
    parser.add_argument("--confirm", action="store_true", help="Benar-benar menghapus data")
    args = parser.parse_args()

    async def _main() -> int:
        try:
            return await _run(args.confirm)
        finally:
            await shutdown_database()

    return asyncio.run(_main())


if __name__ == "__main__":
    sys.exit(main())
