"""KF-08 Shared Activities: daftar aktivitas bersama pasangan."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends
from fastapi.responses import JSONResponse

from ..dates import format_datetime_for_client, now
from ..db.pool import get_pool
from ..errors import NotFoundError
from ..middleware.auth import CurrentUser, require_auth
from ..models import ActivityCreateRequest, ActivityUpdateRequest
from ..repo.queries import ACTIVITY_LIST
from ..repo.shared import serialize_row
from ._helpers import couple_of, list_response

router = APIRouter(prefix="/activities", tags=["activities"])

_RETURNING = (
    "RETURNING id, couple_id, user_id, title, description, done, done_by, done_at, created_at"
)


@router.get("")
async def list_activities(user: Annotated[CurrentUser, Depends(require_auth)]) -> JSONResponse:
    pool = await get_pool()
    rows = await pool.fetch(ACTIVITY_LIST, couple_of(user))
    return list_response(list(rows))


@router.post("", status_code=201)
async def create_activity(
    payload: ActivityCreateRequest, user: Annotated[CurrentUser, Depends(require_auth)]
) -> JSONResponse:
    pool = await get_pool()
    row = await pool.fetchrow(
        "INSERT INTO activities (couple_id, user_id, title, description) "
        "VALUES ($1, $2, $3, $4) "
        f"{_RETURNING}",
        couple_of(user),
        user.id,
        payload.title,
        payload.description or None,
    )
    return JSONResponse(status_code=201, content=serialize_row(row))


@router.put("/{activity_id}")
async def update_activity(
    activity_id: int,
    payload: ActivityUpdateRequest,
    user: Annotated[CurrentUser, Depends(require_auth)],
) -> JSONResponse:
    couple_id = couple_of(user)
    pool = await get_pool()

    existing = await pool.fetchrow(
        "SELECT * FROM activities WHERE id = $1 AND couple_id = $2", activity_id, couple_id
    )
    if existing is None:
        raise NotFoundError("Aktivitas tidak ditemukan.")

    row = await pool.fetchrow(
        "UPDATE activities SET title = $1, description = $2 WHERE id = $3 AND couple_id = $4 "
        f"{_RETURNING}",
        payload.title if payload.title is not None else existing["title"],
        (payload.description or None)
        if payload.description is not None
        else existing["description"],
        activity_id,
        couple_id,
    )
    return JSONResponse(content=serialize_row(row))


@router.patch("/{activity_id}/toggle")
async def toggle_activity(
    activity_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> JSONResponse:
    couple_id = couple_of(user)
    pool = await get_pool()

    existing = await pool.fetchrow(
        "SELECT id, done FROM activities WHERE id = $1 AND couple_id = $2", activity_id, couple_id
    )
    if existing is None:
        raise NotFoundError("Aktivitas tidak ditemukan.")

    next_done = 0 if existing["done"] else 1
    row = await pool.fetchrow(
        "UPDATE activities SET done = $1, done_by = $2, done_at = $3 "
        "WHERE id = $4 AND couple_id = $5 "
        f"{_RETURNING}",
        next_done,
        user.id if next_done else None,
        format_datetime_for_client(now()) if next_done else None,
        activity_id,
        couple_id,
    )
    return JSONResponse(content=serialize_row(row))


@router.delete("/{activity_id}")
async def delete_activity(
    activity_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> dict[str, str]:
    pool = await get_pool()
    deleted = await pool.fetchval(
        "DELETE FROM activities WHERE id = $1 AND couple_id = $2 RETURNING id",
        activity_id,
        couple_of(user),
    )
    if deleted is None:
        raise NotFoundError("Aktivitas tidak ditemukan.")
    return {"message": "Aktivitas dihapus."}
