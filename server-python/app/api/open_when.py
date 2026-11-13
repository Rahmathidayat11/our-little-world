"""KF-06 Open When: pesan bersyarat untuk dibuka saat momen tertentu."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends
from fastapi.responses import JSONResponse

from ..db.pool import get_pool
from ..errors import NotFoundError
from ..middleware.auth import CurrentUser, require_auth
from ..models import OpenWhenCreateRequest, OpenWhenItem, OpenWhenUpdateRequest
from ..repo.queries import OPEN_WHEN_LIST
from ..repo.shared import serialize_row
from ._helpers import couple_of, list_response

router = APIRouter(prefix="/open-when", tags=["open-when"])

_RETURNING = "RETURNING id, couple_id, user_id, category, title, content, created_at"


@router.get("")
async def list_messages(user: Annotated[CurrentUser, Depends(require_auth)]) -> JSONResponse:
    pool = await get_pool()
    rows = await pool.fetch(OPEN_WHEN_LIST, couple_of(user))
    return list_response(list(rows))


@router.get("/{message_id}", response_model=OpenWhenItem)
async def get_message(message_id: int, user: Annotated[CurrentUser, Depends(require_auth)]):
    pool = await get_pool()
    row = await pool.fetchrow(
        "SELECT * FROM open_when WHERE id = $1 AND couple_id = $2",
        message_id,
        couple_of(user),
    )
    if row is None:
        raise NotFoundError("Pesan tidak ditemukan.")
    return serialize_row(row)


@router.post("", response_model=OpenWhenItem, status_code=201)
async def create_message(
    payload: OpenWhenCreateRequest, user: Annotated[CurrentUser, Depends(require_auth)]
):
    pool = await get_pool()
    row = await pool.fetchrow(
        "INSERT INTO open_when (couple_id, user_id, category, title, content) "
        "VALUES ($1, $2, $3, $4, $5) "
        f"{_RETURNING}",
        couple_of(user),
        user.id,
        payload.category.lower(),
        payload.title,
        payload.content,
    )
    return serialize_row(row)


@router.put("/{message_id}", response_model=OpenWhenItem)
async def update_message(
    message_id: int,
    payload: OpenWhenUpdateRequest,
    user: Annotated[CurrentUser, Depends(require_auth)],
):
    couple_id = couple_of(user)
    pool = await get_pool()

    existing = await pool.fetchrow(
        "SELECT id, category, title, content FROM open_when WHERE id = $1 AND couple_id = $2",
        message_id,
        couple_id,
    )
    if existing is None:
        raise NotFoundError("Pesan tidak ditemukan.")

    row = await pool.fetchrow(
        "UPDATE open_when SET category = $1, title = $2, content = $3 "
        "WHERE id = $4 AND couple_id = $5 "
        f"{_RETURNING}",
        payload.category.lower() if payload.category is not None else existing["category"],
        payload.title if payload.title is not None else existing["title"],
        payload.content if payload.content is not None else existing["content"],
        message_id,
        couple_id,
    )
    return serialize_row(row)


@router.delete("/{message_id}")
async def delete_message(
    message_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> dict[str, str]:
    pool = await get_pool()
    deleted = await pool.fetchval(
        "DELETE FROM open_when WHERE id = $1 AND couple_id = $2 RETURNING id",
        message_id,
        couple_of(user),
    )
    if deleted is None:
        raise NotFoundError("Pesan tidak ditemukan.")
    return {"message": "Pesan dihapus."}
