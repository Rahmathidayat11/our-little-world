"""Pengujian unit tanpa database: keamanan, tanggal, dan pemodelan input."""

from __future__ import annotations

import time
from datetime import UTC

import pytest

from app.data.questions import QUESTION_POOL, question_for_date
from app.dates import format_datetime_for_client, today_iso
from app.errors import _first_validation_message
from app.repo.shared import image_payload
from app.security import (
    create_access_token,
    decode_access_token,
    generate_couple_code,
    hash_password,
    needs_rehash,
    normalize_couple_code,
    verify_password,
)

# ------------------------------------------------------------------- Keamanan


def test_hash_dan_verifikasi_password() -> None:
    digest = hash_password("rahasia-sekali-123")
    assert digest.startswith("$argon2")
    assert verify_password("rahasia-sekali-123", digest)
    assert not verify_password("salah", digest)


def test_hash_selalu_berbeda_untuk_password_sama() -> None:
    assert hash_password("sama") != hash_password("sama")


def test_verifikasi_bcrypt_lama() -> None:
    import bcrypt

    legacy = bcrypt.hashpw(b"password-lama", bcrypt.gensalt(rounds=4)).decode()
    assert verify_password("password-lama", legacy)
    assert needs_rehash(legacy) is True


def test_verifikasi_hash_tidak_dikenal() -> None:
    assert verify_password("apa pun", "bukan-hash") is False
    assert verify_password("", "") is False


def test_password_sangat_panjang_tidak_error() -> None:
    panjang = "a" * 5000
    digest = hash_password(panjang)
    assert verify_password(panjang, digest)


def test_token_jwt_bolak_balik() -> None:
    token, expires_in = create_access_token(42, "bunga")
    payload = decode_access_token(token)
    assert payload["id"] == 42
    assert payload["username"] == "bunga"
    assert expires_in > 0
    assert payload["iss"] == "our-little-world"


def test_token_kedaluwarsa_ditolak() -> None:
    import jwt

    from app.config import get_settings

    settings = get_settings()
    now = int(time.time())
    expired = jwt.encode(
        {"id": 1, "username": "x", "sub": "1", "iat": now - 100, "exp": now - 10,
         "iss": "our-little-world"},
        settings.jwt_secret,
        algorithm=settings.algorithm,
    )
    with pytest.raises(jwt.ExpiredSignatureError):
        decode_access_token(expired)


def test_kode_pasangan_berformat_benar() -> None:
    code = generate_couple_code()
    assert code.startswith("LOVE-")
    assert len(code) == 11
    assert normalize_couple_code(" love-abcd23 ") == "LOVE-ABCD23"


# ---------------------------------------------------------------------- Tanggal


def test_today_iso_format() -> None:
    value = today_iso()
    assert len(value) == 10 and value[4] == "-" and value[7] == "-"


def test_format_datetime_ala_javascript() -> None:
    from datetime import datetime

    value = datetime(2024, 5, 1, 12, 30, 15, 250_000, tzinfo=UTC)
    assert format_datetime_for_client(value) == "2024-05-01T12:30:15.250Z"
    assert format_datetime_for_client(None) is None


# ------------------------------------------------------------------- Pertanyaan


def test_pertanyaan_stabil_untuk_tanggal_sama() -> None:
    assert question_for_date("2025-01-01") == question_for_date("2025-01-01")


def test_pertanyaan_berasal_dari_pool() -> None:
    assert question_for_date("2030-07-15") in QUESTION_POOL


# ---------------------------------------------------------------------- Gambar


def test_image_payload_data_url() -> None:
    payload = image_payload("data:image/png;base64,aGVsbG8=")
    assert payload is not None
    mime, data = payload
    assert mime == "image/png"
    assert data == b"hello"


def test_image_payload_invalid() -> None:
    assert image_payload(None) is None
    assert image_payload("") is None
    assert image_payload("bukan data url") is None


# ------------------------------------------------------- Pesan validasi ramah


def test_pesan_validasi_missing() -> None:
    message = _first_validation_message([{"loc": ("body", "title"), "type": "missing", "msg": "x"}])
    assert message == "Judul wajib diisi."


def test_pesan_validasi_tipe_tanggal() -> None:
    message = _first_validation_message(
        [{"loc": ("body", "reveal_date"), "type": "date_parsing", "msg": "x"}]
    )
    assert "Tanggal muncul" in message
