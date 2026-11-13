"""KF-01 Registrasi & Login, KF-14 Logout.

Pendaftaran hanya bisa lewat KODE PASANGAN (mis. LOVE-7K2Q4M) yang dibagikan
dari halaman Profil. Tidak ada jalur kode master dan satu kode maksimal dipakai
dua orang, sehingga orang lain tidak dapat membuat akun di dunia kalian.
"""

from __future__ import annotations

import logging
from typing import Annotated

import asyncpg
from fastapi import APIRouter, Depends, Request, status

from ..db.pool import get_pool, transaction
from ..errors import AuthError, ConflictError, ForbiddenError
from ..middleware.auth import CurrentUser, require_auth
from ..middleware.rate_limit import client_ip, login_limiter, register_limiter
from ..models import LoginRequest, MeResponse, RegisterRequest, SessionResponse
from ..repo.shared import (
    couple_by_code,
    public_user_by_id,
    user_by_username,
)
from ..security import (
    MAX_COUPLE_MEMBERS,
    create_access_token,
    hash_password,
    needs_rehash,
    verify_password,
)

logger = logging.getLogger("olw.auth")

router = APIRouter(prefix="/auth", tags=["auth"])

# Hash pengganti agar waktu respons login untuk username tak dikenal tetap
# mirip dengan username yang ada (mencegah enumerasi akun via timing).
_DUMMY_HASH = hash_password("dummy-password-for-timing")


@router.post("/register", response_model=SessionResponse, status_code=status.HTTP_201_CREATED)
async def register(payload: RegisterRequest, request: Request) -> SessionResponse:
    register_limiter.hit(f"register:{client_ip(request)}")

    couple = await couple_by_code(payload.invite_code)
    if couple is None:
        raise ForbiddenError("Kode pasangan salah.")

    couple_id = int(couple["id"])

    if await user_by_username(payload.username) is not None:
        raise ConflictError("Username sudah terdaftar.")

    password_hash = hash_password(payload.password)
    display_name = (payload.display_name or "").strip() or payload.username.lower()

    try:
        async with transaction() as conn:
            # Kunci baris pasangan agar dua pendaftaran bersamaan tidak
            # sama-sama lolos batas dua anggota.
            if (
                await conn.fetchval(
                    "SELECT id FROM couples WHERE id = $1 FOR UPDATE", couple_id
                )
                is None
            ):
                raise ForbiddenError("Kode pasangan salah.")

            members = int(
                await conn.fetchval(
                    "SELECT COUNT(*)::int FROM users WHERE couple_id = $1", couple_id
                )
            )
            if members >= MAX_COUPLE_MEMBERS:
                raise ForbiddenError(
                    "Kode pasangan ini sudah dipakai. Setiap pasangan hanya untuk dua orang."
                )

            user_id = int(
                await conn.fetchval(
                    "INSERT INTO users (couple_id, username, password_hash, display_name) "
                    "VALUES ($1, $2, $3, $4) RETURNING id",
                    couple_id,
                    payload.username.lower(),
                    password_hash,
                    display_name,
                )
            )
    except asyncpg.UniqueViolationError as exc:
        raise ConflictError("Username sudah terdaftar.") from exc

    user = await public_user_by_id(user_id)
    if user is None:
        raise AuthError("Akun gagal dibuat. Silakan coba lagi.")

    token, _ = create_access_token(user_id, user["username"])
    logger.info("Pengguna baru bergabung (user_id=%s, couple_id=%s)", user_id, couple_id)

    return SessionResponse(token=token, user=user, joined_existing=True)


@router.post("/login", response_model=SessionResponse)
async def login(payload: LoginRequest, request: Request) -> SessionResponse:
    username = payload.username.strip().lower()

    # Batas per IP dan per (IP+username) agar brute force tetap terhenti
    # tanpa mengunci korban dari jaringan lain.
    login_limiter.hit(f"login:ip:{client_ip(request)}")
    login_limiter.hit(f"login:pair:{client_ip(request)}:{username}")

    row = await user_by_username(username)
    stored_hash = row["password_hash"] if row is not None else _DUMMY_HASH
    valid = verify_password(payload.password, stored_hash)

    if row is None or not valid:
        raise AuthError("Username atau password salah.")

    user_id = int(row["id"])

    # Tingkatkan hash lama (bcrypt dari backend Node) ke Argon2id saat login.
    if needs_rehash(stored_hash):
        try:
            pool = await get_pool()
            await pool.execute(
                "UPDATE users SET password_hash = $1 WHERE id = $2",
                hash_password(payload.password),
                user_id,
            )
        except Exception:  # noqa: BLE001 - rehash bersifat opsional
            logger.warning("Gagal memperbarui hash password untuk user_id=%s", user_id)

    user = await public_user_by_id(user_id)
    if user is None:
        raise AuthError("Akun tidak ditemukan.")

    token, _ = create_access_token(user_id, user["username"])
    return SessionResponse(token=token, user=user)


@router.get("/me", response_model=MeResponse)
async def me(user: Annotated[CurrentUser, Depends(require_auth)]) -> MeResponse:
    return MeResponse(
        user={
            "id": user.id,
            "username": user.username,
            "display_name": user.display_name,
            "bio": user.bio,
            "has_avatar": user.has_avatar,
        }
    )


@router.post("/logout")
async def logout(_: Annotated[CurrentUser, Depends(require_auth)]) -> dict[str, str]:
    """JWT bersifat stateless; klien menghapus tokennya untuk mengakhiri sesi."""
    return {"message": "Sesi berhasil diakhiri."}
