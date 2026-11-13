"""KF-05 Love Letters: surat cinta."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends
from fastapi.responses import JSONResponse

from ..db.pool import get_pool
from ..errors import NotFoundError
from ..middleware.auth import CurrentUser, require_auth
from ..models import LetterCreateRequest, LetterItem, LetterUpdateRequest
from ..repo.queries import LETTER_LIST
from ..repo.shared import serialize_row
from ._helpers import couple_of, list_response

router = APIRouter(prefix="/letters", tags=["letters"])

_RETURNING = (
    "RETURNING id, couple_id, user_id, title, recipient, content, favorite, "
    "created_at, updated_at"
)


@router.get("")
async def list_letters(user: Annotated[CurrentUser, Depends(require_auth)]) -> JSONResponse:
    pool = await get_pool()
    rows = await pool.fetch(LETTER_LIST, couple_of(user))
    return list_response(list(rows))


@router.get("/{letter_id}", response_model=LetterItem)
async def get_letter(letter_id: int, user: Annotated[CurrentUser, Depends(require_auth)]):
    pool = await get_pool()
    row = await pool.fetchrow(
        "SELECT * FROM letters WHERE id = $1 AND couple_id = $2",
        letter_id,
        couple_of(user),
    )
    if row is None:
        raise NotFoundError("Surat tidak ditemukan.")
    return serialize_row(row)


@router.post("", response_model=LetterItem, status_code=201)
async def create_letter(
    payload: LetterCreateRequest, user: Annotated[CurrentUser, Depends(require_auth)]
):
    pool = await get_pool()
    row = await pool.fetchrow(
        "INSERT INTO letters (couple_id, user_id, title, recipient, content) "
        "VALUES ($1, $2, $3, $4, $5) "
        f"{_RETURNING}",
        couple_of(user),
        user.id,
        payload.title,
        payload.recipient or None,
        payload.content,
    )
    return serialize_row(row)


@router.put("/{letter_id}", response_model=LetterItem)
async def update_letter(
    letter_id: int,
    payload: LetterUpdateRequest,
    user: Annotated[CurrentUser, Depends(require_auth)],
):
    couple_id = couple_of(user)
    pool = await get_pool()

    existing = await pool.fetchrow(
        "SELECT id, title, recipient, content, favorite FROM letters "
        "WHERE id = $1 AND couple_id = $2",
        letter_id,
        couple_id,
    )
    if existing is None:
        raise NotFoundError("Surat tidak ditemukan.")

    if payload.favorite is not None:
        favorite = 1 if payload.favorite else 0
    else:
        favorite = int(existing["favorite"])

    row = await pool.fetchrow(
        "UPDATE letters SET title = $1, recipient = $2, content = $3, favorite = $4, "
        "updated_at = now() WHERE id = $5 AND couple_id = $6 "
        f"{_RETURNING}",
        payload.title if payload.title is not None else existing["title"],
        (payload.recipient or None) if payload.recipient is not None else existing["recipient"],
        payload.content if payload.content is not None else existing["content"],
        favorite,
        letter_id,
        couple_id,
    )
    return serialize_row(row)


@router.delete("/{letter_id}")
async def delete_letter(
    letter_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> dict[str, str]:
    pool = await get_pool()
    deleted = await pool.fetchval(
        "DELETE FROM letters WHERE id = $1 AND couple_id = $2 RETURNING id",
        letter_id,
        couple_of(user),
    )
    if deleted is None:
        raise NotFoundError("Surat tidak ditemukan.")
    return {"message": "Surat dihapus."}
