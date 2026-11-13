"""Membuat "dunia pasangan" pertama saat database masih kosong.

Pendaftaran hanya bisa lewat kode pasangan (LOVE-XXXXXX), sehingga database
baru tidak memiliki jalan masuk. Skrip ini membuat satu pasangan + akun
pertama, lalu menampilkan kode untuk dibagikan ke pasangan.

Jalankan dari folder server-python:
    python -m app.scripts.bootstrap --username bunga --password rahasia --name "Bunga"
    python -m app.scripts.bootstrap     (hanya melihat status)

Nilai lain bisa diambil dari .env: BOOTSTRAP_USERNAME, BOOTSTRAP_PASSWORD,
BOOTSTRAP_NAME.
"""

from __future__ import annotations

import argparse
import asyncio
import os
import sys

from ..config import configure_logging, get_settings
from ..db import shutdown_database, startup_database
from ..db.pool import get_pool
from ..repo.shared import create_couple_with_user
from ..security import MIN_PASSWORD_LENGTH, hash_password


async def _show_status() -> None:
    pool = await get_pool()
    couples = await pool.fetch(
        "SELECT c.id, c.code, COUNT(u.id)::int AS members "
        "FROM couples c LEFT JOIN users u ON u.couple_id = c.id "
        "GROUP BY c.id ORDER BY c.id ASC"
    )

    if not couples:
        print("Database masih kosong: belum ada pasangan maupun akun.")
        print("Buat yang pertama dengan:")
        print(
            '  python -m app.scripts.bootstrap --username NAMA_AKUN '
            '--password PASSWORD --name "Nama Tampilan"'
        )
        return

    print("Database sudah berisi:")
    for couple in couples:
        members = [
            row["username"]
            for row in await pool.fetch(
                "SELECT username FROM users WHERE couple_id = $1 ORDER BY id ASC", couple["id"]
            )
        ]
        suffix = f": {', '.join(members)}" if members else ""
        print(f"  - {couple['code']} ({couple['members']}/2 anggota){suffix}")

    print(
        "\nSkrip ini tidak mengubah apa pun. Bagikan kode di atas ke pasanganmu "
        "agar ia bisa mendaftar."
    )


async def _run(args: argparse.Namespace) -> int:
    username = (args.username or os.getenv("BOOTSTRAP_USERNAME") or "").strip().lower()
    password = args.password or os.getenv("BOOTSTRAP_PASSWORD") or ""
    display_name = (args.name or os.getenv("BOOTSTRAP_NAME") or "").strip()

    await startup_database()

    if not username or not password:
        await _show_status()
        return 0

    pool = await get_pool()
    existing = await pool.fetchval("SELECT COUNT(*)::int FROM couples")
    if existing and existing > 0:
        print("Database sudah punya pasangan. Bootstrap hanya untuk database kosong.")
        await _show_status()
        return 1

    if len(username) < 3:
        print("Username minimal 3 karakter.")
        return 1
    if len(password) < MIN_PASSWORD_LENGTH:
        print(f"Password minimal {MIN_PASSWORD_LENGTH} karakter.")
        return 1

    couple_id, user_id, code = await create_couple_with_user(
        username=username,
        password_hash=hash_password(password),
        display_name=display_name or username,
    )

    print("\nSelesai. Dunia pasangan pertama sudah dibuat.")
    print(f"  Akun     : {username} (id {user_id})")
    print(f"  Pasangan : id {couple_id}")
    print(f"  KODE     : {code}")
    print(
        "\nSimpan kode ini. Pasanganmu memasukkannya di halaman daftar "
        "untuk langsung terhubung."
    )
    return 0


def main() -> int:
    configure_logging(get_settings().log_level)

    parser = argparse.ArgumentParser(description="Bootstrap dunia pasangan pertama.")
    parser.add_argument("--username", help="Username akun pertama")
    parser.add_argument("--password", help="Password akun pertama")
    parser.add_argument("--name", help="Nama tampilan")
    args = parser.parse_args()

    async def _main() -> int:
        try:
            return await _run(args)
        finally:
            await shutdown_database()

    return asyncio.run(_main())


if __name__ == "__main__":
    sys.exit(main())
