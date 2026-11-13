"""KF-11 Music Player: lagu latar bersama dalam satu pasangan."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends
from fastapi.responses import JSONResponse

from ..db.pool import get_pool
from ..errors import NotFoundError
from ..middleware.auth import CurrentUser, require_auth
from ..models import SongCreateRequest
from ..repo.queries import SONG_LIST
from ..repo.shared import serialize_row
from ._helpers import couple_of, list_response

router = APIRouter(prefix="/songs", tags=["songs"])

_RETURNING = "RETURNING id, couple_id, user_id, title, artist, url, created_at"


@router.get("")
async def list_songs(user: Annotated[CurrentUser, Depends(require_auth)]) -> JSONResponse:
    pool = await get_pool()
    rows = await pool.fetch(SONG_LIST, couple_of(user))
    return list_response(list(rows))


@router.post("", status_code=201)
async def create_song(
    payload: SongCreateRequest, user: Annotated[CurrentUser, Depends(require_auth)]
) -> JSONResponse:
    pool = await get_pool()
    row = await pool.fetchrow(
        "INSERT INTO songs (couple_id, user_id, title, artist, url) "
        "VALUES ($1, $2, $3, $4, $5) "
        f"{_RETURNING}",
        couple_of(user),
        user.id,
        (payload.title or "").strip() or "Lagu Spotify",
        (payload.artist or "").strip() or None,
        payload.url,
    )
    return JSONResponse(status_code=201, content=serialize_row(row))


@router.delete("/{song_id}")
async def delete_song(
    song_id: int, user: Annotated[CurrentUser, Depends(require_auth)]
) -> dict[str, str]:
    pool = await get_pool()
    deleted = await pool.fetchval(
        "DELETE FROM songs WHERE id = $1 AND couple_id = $2 RETURNING id",
        song_id,
        couple_of(user),
    )
    if deleted is None:
        raise NotFoundError("Lagu tidak ditemukan.")
    return {"message": "Lagu dihapus."}
