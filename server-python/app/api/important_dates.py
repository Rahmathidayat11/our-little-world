"""KF-09 Important Dates: tanggal penting pasangan."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends
from fastapi.responses import JSONResponse

from ..db.pool import get_pool
from ..errors import NotFoundError
from ..middleware.auth import CurrentUser, require_auth
from ..models import ImportantDateCreateRequest, ImportantDateUpdateRequest
from ..repo.queries import IMPORTANT_DATE_LIST
from ..repo.shared import serialize_row
from ._helpers import couple_of, list_response

router = APIRouter(prefix="/important-dates", tags=["important-dates"])

_RETURNING = 'RETURNING id, couple_id, user_id, title, "date", type, recurring, note, created_at'


def _as_flag(value: bool | int | None, default: int) -> int:
    if value is None:
        return default
    return 1 if value else 0


@router.get("")
async def list_dates(user: Annotated[CurrentUser, Depends(require_auth)]) -> JSONResponse:
    pool = await get_pool()
    rows = await pool.fetch(IMPORTANT_DATE_LIST, couple_of(user))
    return list_response(list(rows))


@router.post("", status_code=201)
async def create_date(
    payload: ImportantDateCreateRequest, user: Annotated[CurrentUser, Depends(require_auth)]
) -> JSONResponse:
    pool = await get_pool()
    row = await pool.fetchrow(
        'INSERT INTO important_dates (couple_id, user_id, title, "date", type, recurring, note) '
        "VALUES ($1, $2, $3, $4, $5, $6, $7) "
        f"{_RETURNING}",
        couple_of(user),
        user.id,
        payload.title,
        payload.date,
        payload.type or "lainnya",
        _as_flag(payload.recurring, 1),
        payload.note or None,
    )
    return JSONResponse(status_code=201, content=serialize_row(row))


@router.put("/{date_id}")
async def update_date(
    date_id: int,
    payload: ImportantDateUpdateRequest,
    user: Annotated[CurrentUser, Depends(require_auth)],
) -> JSONResponse:
    couple_id = couple_of(user)
    pool = await get_pool()

    existing = await pool.fetchrow(
        "SELECT * FROM important_dates WHERE id = $1 AND couple_id = $2", date_id, couple_id
    )
    if existing is None:
        raise NotFoundError("Tanggal tidak ditemukan.")

    row = await pool.fetchrow(
        'UPDATE important_dates SET title = $1, "date" = $2, type = $3, recurring = $4, '
        "note = $5 WHERE id = $6 AND couple_id = $7 "
        f"{_RETURNING}",
        payload.title if payload.title is not None else existing["title"],
        payload.date if payload.date is not None else existing["date"],
        payload.type if payload.type is not None else existing["type"],
        _as_flag(payload.recurring, int(existing["recurring"])),
        (payload.note or None) if payload.note is not None else existing["note"],
        date_id,
        couple_id,
    )
    return JSONResponse(content=serialize_row(row))


@router.delete("/{date_id}")
async def delete_date(
    date_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> dict[str, str]:
    pool = await get_pool()
    deleted = await pool.fetchval(
        "DELETE FROM important_dates WHERE id = $1 AND couple_id = $2 RETURNING id",
        date_id,
        couple_of(user),
    )
    if deleted is None:
        raise NotFoundError("Tanggal tidak ditemukan.")
    return {"message": "Tanggal dihapus."}
