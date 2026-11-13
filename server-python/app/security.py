"""Primitif keamanan: hash password, JWT, dan generator kode pasangan."""

from __future__ import annotations

import hashlib
import hmac
import secrets
import string
from datetime import UTC, datetime, timedelta
from typing import Any

import bcrypt
import jwt
from argon2 import PasswordHasher
from argon2.exceptions import InvalidHashError, VerifyMismatchError

from .config import get_settings

# Argon2id untuk hash baru; bcrypt tetap didukung agar hash lama (dari backend
# Node sebelumnya) bisa diverifikasi tanpa memaksa semua pengguna reset password.
_argon2 = PasswordHasher(time_cost=3, memory_cost=65536, parallelism=2, hash_len=32, salt_len=16)

MAX_PASSWORD_BYTES = 72  # batas keras bcrypt
MIN_PASSWORD_LENGTH = 8


def hash_password(password: str) -> str:
    """Hash password. Selalu memakai Argon2id untuk data baru."""
    # Batasi panjang agar input raksasa tidak menghabiskan CPU.
    return _argon2.hash(password[:4096])


def verify_password(password: str, stored_hash: str) -> bool:
    if not password or not stored_hash:
        return False

    candidate = password.encode("utf-8")[:MAX_PASSWORD_BYTES]

    if stored_hash.startswith("$argon2"):
        try:
            return _argon2.verify(stored_hash, password[:4096])
        except (VerifyMismatchError, InvalidHashError, ValueError):
            return False

    if stored_hash.startswith(("$2a$", "$2b$", "$2y$")):
        try:
            return bcrypt.checkpw(candidate, stored_hash.encode("utf-8"))
        except ValueError:
            return False

    return False


def needs_rehash(stored_hash: str) -> bool:
    """True bila hash lama sebaiknya ditingkatkan ke Argon2id setelah login."""
    if stored_hash.startswith("$argon2"):
        try:
            return _argon2.check_needs_rehash(stored_hash)
        except (InvalidHashError, ValueError):
            return True
    return True


def password_digest(token: str) -> str:
    """Sidik jari token untuk keperluan revokasi/log tanpa menyimpan token asli."""
    return hashlib.sha256(token.encode("utf-8")).hexdigest()[:32]


# --------------------------------------------------------------------------- JWT


def create_access_token(user_id: int, username: str) -> tuple[str, int]:
    """Buat JWT. Mengembalikan (token, expires_in_detik)."""
    settings = get_settings()
    expires_in = settings.jwt_expires_minutes * 60
    now = datetime.now(UTC)

    payload: dict[str, Any] = {
        "id": user_id,
        "username": username,
        "iat": int(now.timestamp()),
        "exp": int((now + timedelta(seconds=expires_in)).timestamp()),
        "iss": "our-little-world",
        "sub": str(user_id),
    }

    token = jwt.encode(payload, settings.jwt_secret, algorithm=settings.algorithm)
    return token, expires_in


def decode_access_token(token: str) -> dict[str, Any]:
    """Verifikasi JWT. Melempar jwt.InvalidTokenError bila tidak valid."""
    settings = get_settings()
    return jwt.decode(
        token,
        settings.jwt_secret,
        algorithms=[settings.algorithm],
        issuer="our-little-world",
        options={"require": ["exp", "iat", "sub", "id"]},
    )


# ------------------------------------------------------------------ Kode pasangan

# Tanpa huruf/angka yang mudah tertukar (0/O, 1/I/L).
CODE_ALPHABET = "ABCDEFGHJKMNPQRSTUVWXYZ23456789"
CODE_LENGTH = 6
CODE_PREFIX = "LOVE"
MAX_COUPLE_MEMBERS = 2
USERNAME_ALPHABET = string.ascii_lowercase + string.digits + "._-"


def generate_couple_code() -> str:
    body = "".join(secrets.choice(CODE_ALPHABET) for _ in range(CODE_LENGTH))
    return f"{CODE_PREFIX}-{body}"


def normalize_couple_code(value: str | None) -> str:
    return "".join(str(value or "").upper().split())


def constant_time_equals(left: str, right: str) -> bool:
    return hmac.compare_digest(left.encode("utf-8"), right.encode("utf-8"))
