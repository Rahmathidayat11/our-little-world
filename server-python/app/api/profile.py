"""KF-12 Profile Settings + data pasangan (anggota, kode, foto profil)."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends, Response

from ..db.pool import get_pool
from ..errors import NotFoundError, ValidationError
from ..middleware.auth import CurrentUser, require_auth
from ..models import CoupleInfo, UpdateProfileRequest, UserProfile
from ..repo.queries import PUBLIC_USER_COLUMNS
from ..repo.shared import couple_member_count, serialize_row, users_in_couple
from ..security import MAX_COUPLE_MEMBERS
from ._helpers import couple_of, image_response

router = APIRouter(prefix="/profile", tags=["profile"])


@router.get("/users", response_model=list[UserProfile])
async def list_users(user: Annotated[CurrentUser, Depends(require_auth)]):
    return await users_in_couple(couple_of(user))


@router.get("/couple", response_model=CoupleInfo)
async def couple_info(user: Annotated[CurrentUser, Depends(require_auth)]) -> CoupleInfo:
    couple_id = couple_of(user)
    pool = await get_pool()

    couple = await pool.fetchrow(
        "SELECT id, code, created_at FROM couples WHERE id = $1", couple_id
    )
    if couple is None:
        raise NotFoundError("Data pasangan tidak ditemukan.")

    members = await couple_member_count(couple_id)
    return CoupleInfo(
        code=couple["code"],
        member_count=members,
        max_members=MAX_COUPLE_MEMBERS,
        connected=members >= MAX_COUPLE_MEMBERS,
    )


@router.get(
    "/users/{user_id}/avatar",
    responses={200: {"content": {"image/*": {}}}, 404: {"description": "Tidak ditemukan"}},
)
async def user_avatar(
    user_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> Response:
    couple_id = couple_of(user)
    pool = await get_pool()

    row = await pool.fetchrow(
        "SELECT avatar FROM users WHERE id = $1 AND couple_id = $2", user_id, couple_id
    )
    if row is None or not row["avatar"]:
        return image_response(None, "Foto profil tidak ditemukan.")

    return image_response(row["avatar"], "Format foto profil tidak dikenali.")


@router.get("", response_model=UserProfile)
async def get_profile(user: Annotated[CurrentUser, Depends(require_auth)]):
    pool = await get_pool()
    row = await pool.fetchrow(f"SELECT {PUBLIC_USER_COLUMNS} FROM users WHERE id = $1", user.id)
    if row is None:
        raise NotFoundError("Profil tidak ditemukan.")
    return serialize_row(row)


@router.put("", response_model=UserProfile)
async def update_profile(
    payload: UpdateProfileRequest, user: Annotated[CurrentUser, Depends(require_auth)]
):
    display_name = payload.display_name
    if display_name is not None and not display_name.strip():
        raise ValidationError("Nama tampilan tidak boleh kosong.")

    pool = await get_pool()
    current = await pool.fetchrow(
        "SELECT display_name, avatar, bio FROM users WHERE id = $1", user.id
    )
    if current is None:
        raise NotFoundError("Profil tidak ditemukan.")

    new_name = display_name.strip() if display_name is not None else current["display_name"]
    new_avatar = (payload.avatar or None) if payload.avatar is not None else current["avatar"]
    new_bio = (payload.bio or None) if payload.bio is not None else current["bio"]

    row = await pool.fetchrow(
        f"UPDATE users SET display_name = $1, avatar = $2, bio = $3 WHERE id = $4 "
        f"RETURNING {PUBLIC_USER_COLUMNS}",
        new_name,
        new_avatar,
        new_bio,
        user.id,
    )
    if row is None:
        raise NotFoundError("Profil tidak ditemukan.")
    return serialize_row(row)
