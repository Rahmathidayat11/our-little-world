"""Middleware autentikasi JWT.

Token dibaca dari header `Authorization: Bearer <token>`. Untuk permintaan
gambar (`<img src>`) yang tidak dapat mengirim header, token boleh dikirim
lewat query `?token=...` — hanya untuk metode GET.
"""

from __future__ import annotations

import logging
from dataclasses import dataclass
from typing import Annotated

import jwt
from fastapi import Depends, Request
from fastapi.security import HTTPAuthorizationCredentials, HTTPBearer

from ..db.pool import get_pool
from ..errors import AuthError
from ..security import decode_access_token

logger = logging.getLogger("olw.auth")

# auto_error=False agar format header yang salah tetap dibalas JSON 401 kita.
_bearer_scheme = HTTPBearer(auto_error=False)


@dataclass(frozen=True, slots=True)
class CurrentUser:
    id: int
    couple_id: int | None
    username: str
    display_name: str
    bio: str | None
    has_avatar: bool

    @classmethod
    def from_record(cls, record) -> CurrentUser:
        return cls(
            id=record["id"],
            couple_id=record["couple_id"],
            username=record["username"],
            display_name=record["display_name"],
            bio=record["bio"],
            has_avatar=bool(record["has_avatar"]),
        )


def _extract_token(request: Request, credentials: HTTPAuthorizationCredentials | None) -> str:
    if credentials and credentials.scheme.lower() == "bearer" and credentials.credentials:
        return credentials.credentials.strip()

    # Fallback: URL gambar tidak bisa menyertakan header.
    if request.method == "GET":
        query_token = request.query_params.get("token")
        if query_token:
            return query_token.strip()

    raise AuthError("Token tidak ditemukan. Silakan login kembali.")


async def require_auth(
    request: Request,
    credentials: Annotated[HTTPAuthorizationCredentials | None, Depends(_bearer_scheme)],
) -> CurrentUser:
    """Dependency: memastikan request berasal dari pengguna yang login."""
    token = _extract_token(request, credentials)

    try:
        payload = decode_access_token(token)
    except jwt.ExpiredSignatureError as exc:
        raise AuthError("Sesi tidak valid atau telah berakhir.") from exc
    except jwt.InvalidTokenError as exc:
        raise AuthError("Sesi tidak valid atau telah berakhir.") from exc

    user_id = payload.get("id")
    if not isinstance(user_id, int):
        raise AuthError("Sesi tidak valid atau telah berakhir.")

    pool = await get_pool()
    record = await pool.fetchrow(
        "SELECT id, couple_id, username, display_name, bio, "
        "(avatar IS NOT NULL AND avatar <> '') AS has_avatar "
        "FROM users WHERE id = $1",
        user_id,
    )

    if record is None:
        raise AuthError("Akun tidak ditemukan.")

    return CurrentUser.from_record(record)
