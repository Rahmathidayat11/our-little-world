"""Fungsi data bersama: pengguna, pasangan, dashboard, gambar, dan pertanyaan."""

from __future__ import annotations

import base64
import binascii
import logging
import re
from typing import Any

import asyncpg

from ..data.questions import question_for_date
from ..dates import format_datetime_for_client, today_iso
from ..db.pool import get_pool
from ..security import generate_couple_code, normalize_couple_code
from .queries import ANSWERS_FOR_QUESTION, PUBLIC_USER_COLUMNS, PUBLIC_USER_COLUMNS_U

logger = logging.getLogger("olw.repo")

_DATA_URL = re.compile(r"^data:(image/[a-zA-Z0-9.+-]+);base64,(.+)$", re.DOTALL)


# ---------------------------------------------------------------------- Gambar


def image_payload(value: str | None) -> tuple[str, bytes] | None:
    """Ubah data URL gambar menjadi (mime, bytes). None bila kosong/invalid."""
    if not value:
        return None

    match = _DATA_URL.match(value.strip())
    if not match:
        return None

    mime, raw = match.group(1).lower(), match.group(2)
    try:
        data = base64.b64decode(raw, validate=False)
    except (binascii.Error, ValueError):
        return None

    if not data:
        return None

    return mime, data


# --------------------------------------------------------------------- Pengguna


def serialize_row(record: asyncpg.Record | dict[str, Any]) -> dict[str, Any]:
    """Normalisasi nilai khusus (timestamp -> ISO string ala JavaScript)."""
    result: dict[str, Any] = {}
    for key, value in dict(record).items():
        if key in {"created_at", "updated_at"} and hasattr(value, "isoformat"):
            result[key] = format_datetime_for_client(value)
        else:
            result[key] = value
    return result


def serialize_rows(records: list[asyncpg.Record]) -> list[dict[str, Any]]:
    return [serialize_row(record) for record in records]


async def user_by_username(username: str) -> asyncpg.Record | None:
    pool = await get_pool()
    return await pool.fetchrow(
        "SELECT * FROM users WHERE lower(username) = lower($1) LIMIT 1", username.strip()
    )


async def public_user_by_id(user_id: int) -> dict[str, Any] | None:
    pool = await get_pool()
    record = await pool.fetchrow(
        f"SELECT {PUBLIC_USER_COLUMNS} FROM users WHERE id = $1", user_id
    )
    return serialize_row(record) if record else None


async def couple_member_count(couple_id: int) -> int:
    pool = await get_pool()
    return int(
        await pool.fetchval("SELECT COUNT(*)::int FROM users WHERE couple_id = $1", couple_id)
    )


async def insert_user(
    *,
    couple_id: int,
    username: str,
    password_hash: str,
    display_name: str,
) -> int:
    pool = await get_pool()
    return int(
        await pool.fetchval(
            "INSERT INTO users (couple_id, username, password_hash, display_name) "
            "VALUES ($1, $2, $3, $4) RETURNING id",
            couple_id,
            username,
            password_hash,
            display_name,
        )
    )


async def create_couple_with_user(
    *, username: str, password_hash: str, display_name: str
) -> tuple[int, int, str]:
    """Buat pasangan + akun pertama dalam satu transaksi. (couple_id, user_id, code)."""
    pool = await get_pool()

    for _ in range(5):
        code = generate_couple_code()
        try:
            async with pool.acquire() as conn:
                async with conn.transaction():
                    couple_id = int(
                        await conn.fetchval(
                            "INSERT INTO couples (code) VALUES ($1) RETURNING id", code
                        )
                    )
                    user_id = int(
                        await conn.fetchval(
                            "INSERT INTO users (couple_id, username, password_hash, display_name) "
                            "VALUES ($1, $2, $3, $4) RETURNING id",
                            couple_id,
                            username,
                            password_hash,
                            display_name,
                        )
                    )
            return couple_id, user_id, code
        except asyncpg.UniqueViolationError as exc:
            # Kode kebetulan duplikat -> ulangi; username duplikat -> naikkan.
            if "code" in str(exc).lower() or "couple" in str(exc).lower():
                continue
            raise

    raise RuntimeError("Gagal membuat kode pasangan unik.")


async def couple_by_code(code: str) -> asyncpg.Record | None:
    pool = await get_pool()
    return await pool.fetchrow(
        "SELECT id FROM couples WHERE code = $1", normalize_couple_code(code)
    )


# ------------------------------------------------------------------- Dashboard


async def fetch_dashboard(couple_id: int) -> dict[str, Any]:
    pool = await get_pool()
    today = today_iso()

    counts_row = await pool.fetchrow(
        """
        SELECT
          (SELECT COUNT(*)::int FROM memories        WHERE couple_id = $1) AS memories,
          (SELECT COUNT(*)::int FROM letters         WHERE couple_id = $1) AS letters,
          (SELECT COUNT(*)::int FROM open_when       WHERE couple_id = $1) AS open_when,
          (SELECT COUNT(*)::int FROM activities      WHERE couple_id = $1) AS activities,
          (SELECT COUNT(*)::int FROM activities
            WHERE done = 1 AND couple_id = $1) AS activities_done,
          (SELECT COUNT(*)::int FROM important_dates WHERE couple_id = $1) AS important_dates,
          (SELECT COUNT(*)::int FROM surprises       WHERE couple_id = $1) AS surprises
        """,
        couple_id,
    )

    upcoming_surprises = await pool.fetch(
        """
        SELECT id, title, reveal_date FROM surprises
        WHERE reveal_date >= $1 AND couple_id = $2
        ORDER BY reveal_date ASC LIMIT 5
        """,
        today,
        couple_id,
    )

    upcoming_dates = await pool.fetch(
        'SELECT id, title, "date", type FROM important_dates '
        'WHERE couple_id = $1 ORDER BY "date" ASC LIMIT 5',
        couple_id,
    )

    recent_memories = await pool.fetch(
        """
        SELECT id, title, memory_date,
               (photo IS NOT NULL AND photo <> '') AS has_photo
        FROM memories
        WHERE couple_id = $1
        ORDER BY COALESCE(NULLIF(memory_date, '')::date, created_at::date) DESC
        LIMIT 4
        """,
        couple_id,
    )

    partners = await pool.fetch(
        """
        SELECT id, display_name,
               (avatar IS NOT NULL AND avatar <> '') AS has_avatar
        FROM users WHERE couple_id = $1 ORDER BY created_at ASC, id ASC
        """,
        couple_id,
    )

    return {
        "counts": dict(counts_row) if counts_row else {},
        "upcomingSurprises": serialize_rows(list(upcoming_surprises)),
        "upcomingDates": serialize_rows(list(upcoming_dates)),
        "recentMemories": serialize_rows(list(recent_memories)),
        "partners": serialize_rows(list(partners)),
        "today": today,
    }


# ------------------------------------------------------------- Daily Question


async def get_or_create_question(couple_id: int, date_str: str) -> asyncpg.Record:
    """Ambil/buat pertanyaan untuk (pasangan, tanggal).

    Pertanyaan kini unik per pasangan supaya dua dunia berbeda tidak saling
    menimpa. `ON CONFLICT` menjaga agar permintaan bersamaan tidak membuat
    duplikat.
    """
    pool = await get_pool()
    return await pool.fetchrow(
        """
        INSERT INTO daily_questions (couple_id, question, question_date)
        VALUES ($1, $2, $3)
        ON CONFLICT (couple_id, question_date)
        DO UPDATE SET question = daily_questions.question
        RETURNING id, couple_id, question, question_date, created_at
        """,
        couple_id,
        question_for_date(date_str),
        date_str,
    )


async def answers_for_question(question_id: int, couple_id: int) -> list[dict[str, Any]]:
    pool = await get_pool()
    rows = await pool.fetch(ANSWERS_FOR_QUESTION, question_id, couple_id)
    return serialize_rows(list(rows))


async def users_in_couple(couple_id: int) -> list[dict[str, Any]]:
    pool = await get_pool()
    rows = await pool.fetch(
        f"SELECT {PUBLIC_USER_COLUMNS_U} FROM users u "
        "WHERE u.couple_id = $1 ORDER BY u.created_at ASC, u.id ASC",
        couple_id,
    )
    return serialize_rows(list(rows))


async def touch_letter_updated_at(letter_id: int) -> None:
    pool = await get_pool()
    await pool.execute("UPDATE letters SET updated_at = now() WHERE id = $1", letter_id)
