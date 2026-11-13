"""KF-04 Our Memories: kenangan berupa foto + cerita."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends, Response
from fastapi.responses import JSONResponse

from ..db.pool import get_pool
from ..errors import NotFoundError
from ..middleware.auth import CurrentUser, require_auth
from ..middleware.rate_limit import upload_limiter
from ..models import MemoryCreateRequest, MemoryItem, MemoryUpdateRequest
from ..repo.queries import MEMORY_LIST
from ..repo.shared import serialize_row
from ._helpers import couple_of, image_response, list_response

router = APIRouter(prefix="/memories", tags=["memories"])


@router.get("")
async def list_memories(user: Annotated[CurrentUser, Depends(require_auth)]) -> JSONResponse:
    """Daftar kenangan tanpa base64 foto (hanya penanda has_photo)."""
    pool = await get_pool()
    rows = await pool.fetch(MEMORY_LIST, couple_of(user))
    return list_response(list(rows))


@router.get("/{memory_id}/photo")
async def memory_photo(
    memory_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> Response:
    pool = await get_pool()
    row = await pool.fetchrow(
        "SELECT photo FROM memories WHERE id = $1 AND couple_id = $2",
        memory_id,
        couple_of(user),
    )
    if row is None or not row["photo"]:
        return image_response(None, "Foto tidak ditemukan.")

    return image_response(row["photo"], "Format foto tidak dikenali.")


@router.get("/{memory_id}", response_model=MemoryItem)
async def get_memory(
    memory_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
):
    pool = await get_pool()
    row = await pool.fetchrow(
        "SELECT id, user_id, title, memory_date, description, created_at, "
        "(photo IS NOT NULL AND photo <> '') AS has_photo "
        "FROM memories WHERE id = $1 AND couple_id = $2",
        memory_id,
        couple_of(user),
    )
    if row is None:
        raise NotFoundError("Kenangan tidak ditemukan.")
    return serialize_row(row)


@router.post("", response_model=MemoryItem, status_code=201)
async def create_memory(
    payload: MemoryCreateRequest, user: Annotated[CurrentUser, Depends(require_auth)]
):
    couple_id = couple_of(user)
    if payload.photo:
        upload_limiter.hit(f"upload:memory:{user.id}")

    pool = await get_pool()
    row = await pool.fetchrow(
        "INSERT INTO memories (couple_id, user_id, title, memory_date, description, photo) "
        "VALUES ($1, $2, $3, $4, $5, $6) "
        "RETURNING id, user_id, title, memory_date, description, created_at, "
        "(photo IS NOT NULL AND photo <> '') AS has_photo",
        couple_id,
        user.id,
        payload.title,
        payload.memory_date or None,
        payload.description or None,
        payload.photo or None,
    )
    return serialize_row(row)


@router.put("/{memory_id}", response_model=MemoryItem)
async def update_memory(
    memory_id: int,
    payload: MemoryUpdateRequest,
    user: Annotated[CurrentUser, Depends(require_auth)],
):
    couple_id = couple_of(user)
    if payload.photo:
        upload_limiter.hit(f"upload:memory:{user.id}")

    pool = await get_pool()
    existing = await pool.fetchrow(
        "SELECT id, title, memory_date, description, photo FROM memories "
        "WHERE id = $1 AND couple_id = $2",
        memory_id,
        couple_id,
    )
    if existing is None:
        raise NotFoundError("Kenangan tidak ditemukan.")

    row = await pool.fetchrow(
        "UPDATE memories SET title = $1, memory_date = $2, description = $3, photo = $4 "
        "WHERE id = $5 AND couple_id = $6 "
        "RETURNING id, user_id, title, memory_date, description, created_at, "
        "(photo IS NOT NULL AND photo <> '') AS has_photo",
        payload.title if payload.title is not None else existing["title"],
        (payload.memory_date or None)
        if payload.memory_date is not None
        else existing["memory_date"],
        (payload.description or None)
        if payload.description is not None
        else existing["description"],
        (payload.photo or None) if payload.photo is not None else existing["photo"],
        memory_id,
        couple_id,
    )
    return serialize_row(row)


@router.delete("/{memory_id}")
async def delete_memory(
    memory_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> dict[str, str]:
    pool = await get_pool()
    deleted = await pool.fetchval(
        "DELETE FROM memories WHERE id = $1 AND couple_id = $2 RETURNING id",
        memory_id,
        couple_of(user),
    )
    if deleted is None:
        raise NotFoundError("Kenangan tidak ditemukan.")
    return {"message": "Kenangan dihapus."}
