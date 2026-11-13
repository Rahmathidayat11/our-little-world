"""Pembantu kecil yang dipakai banyak router."""

from __future__ import annotations

import logging
from typing import Any

from fastapi import Response
from fastapi.responses import JSONResponse

from ..errors import ForbiddenError
from ..middleware.auth import CurrentUser
from ..repo.shared import image_payload, serialize_rows

logger = logging.getLogger("olw.api")


def couple_of(user: CurrentUser) -> int:
    """Pastikan akun terhubung ke pasangan sebelum mengakses data bersama."""
    if user.couple_id is None:
        raise ForbiddenError("Akun ini belum terhubung ke pasangan.")
    return user.couple_id


def list_response(rows: list[Any]) -> JSONResponse:
    """Kembalikan baris database dengan format JSON yang sama seperti Node."""
    return JSONResponse(content=serialize_rows(rows))


def image_response(data_url: str | None, not_found_message: str) -> Response:
    """Kirim gambar biner dari data URL, dengan cache privat 1 tahun."""
    payload = image_payload(data_url)
    if payload is None:
        return JSONResponse(status_code=404, content={"error": not_found_message})

    mime, buffer = payload
    return Response(
        content=buffer,
        media_type=mime,
        headers={
            "Cache-Control": "private, max-age=31536000, immutable",
            "Content-Length": str(len(buffer)),
        },
    )
