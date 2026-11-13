"""KF-10 Special Surprise: kejutan yang terbuka pada tanggal tertentu."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends
from fastapi.responses import JSONResponse

from ..dates import today_iso
from ..db.pool import get_pool
from ..errors import NotFoundError
from ..middleware.auth import CurrentUser, require_auth
from ..models import SurpriseCreateRequest, SurpriseUpdateRequest
from ..repo.queries import SURPRISE_LIST
from ..repo.shared import serialize_row
from ._helpers import couple_of

router = APIRouter(prefix="/surprises", tags=["surprises"])

_RETURNING = (
    "RETURNING id, couple_id, user_id, title, content, reveal_date, created_at"
)


def _hide_until_reveal(item: dict, today: str) -> dict:
    revealed = str(item.get("reveal_date") or "") <= today
    item["revealed"] = revealed
    if not revealed:
        item["content"] = None
    return item


@router.get("")
async def list_surprises(user: Annotated[CurrentUser, Depends(require_auth)]) -> JSONResponse:
    pool = await get_pool()
    rows = await pool.fetch(SURPRISE_LIST, couple_of(user))
    today = today_iso()
    return JSONResponse(
        content=[_hide_until_reveal(serialize_row(row), today) for row in rows]
    )


@router.post("", status_code=201)
async def create_surprise(
    payload: SurpriseCreateRequest, user: Annotated[CurrentUser, Depends(require_auth)]
) -> JSONResponse:
    pool = await get_pool()
    row = await pool.fetchrow(
        "INSERT INTO surprises (couple_id, user_id, title, content, reveal_date) "
        "VALUES ($1, $2, $3, $4, $5) "
        f"{_RETURNING}",
        couple_of(user),
        user.id,
        payload.title,
        payload.content,
        payload.reveal_date,
    )
    return JSONResponse(status_code=201, content=serialize_row(row))


@router.put("/{surprise_id}")
async def update_surprise(
    surprise_id: int,
    payload: SurpriseUpdateRequest,
    user: Annotated[CurrentUser, Depends(require_auth)],
) -> JSONResponse:
    couple_id = couple_of(user)
    pool = await get_pool()

    existing = await pool.fetchrow(
        "SELECT * FROM surprises WHERE id = $1 AND couple_id = $2", surprise_id, couple_id
    )
    if existing is None:
        raise NotFoundError("Kejutan tidak ditemukan.")

    row = await pool.fetchrow(
        "UPDATE surprises SET title = $1, content = $2, reveal_date = $3 "
        "WHERE id = $4 AND couple_id = $5 "
        f"{_RETURNING}",
        payload.title if payload.title is not None else existing["title"],
        payload.content if payload.content is not None else existing["content"],
        payload.reveal_date if payload.reveal_date is not None else existing["reveal_date"],
        surprise_id,
        couple_id,
    )
    return JSONResponse(content=serialize_row(row))


@router.delete("/{surprise_id}")
async def delete_surprise(
    surprise_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> dict[str, str]:
    pool = await get_pool()
    deleted = await pool.fetchval(
        "DELETE FROM surprises WHERE id = $1 AND couple_id = $2 RETURNING id",
        surprise_id,
        couple_of(user),
    )
    if deleted is None:
        raise NotFoundError("Kejutan tidak ditemukan.")
    return {"message": "Kejutan dihapus."}
