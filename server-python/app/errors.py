"""Kesalahan aplikasi dan handler error seragam.

Semua respons error berbentuk `{"error": "pesan dalam bahasa Indonesia"}` agar
kontrak API sama dengan backend Node sebelumnya. Detail internal tidak pernah
dibocorkan ke klien.
"""

from __future__ import annotations

import logging
from typing import Any

from fastapi import FastAPI, Request
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse
from starlette.exceptions import HTTPException as StarletteHTTPException

logger = logging.getLogger("olw.errors")

GENERIC_ERROR = "Terjadi kesalahan pada server."


class AppError(Exception):
    """Kesalahan yang sudah dipahami aplikasi (pesan aman untuk klien)."""

    def __init__(self, status_code: int, message: str, headers: dict[str, str] | None = None):
        super().__init__(message)
        self.status_code = status_code
        self.message = message
        self.headers = headers or {}


class ValidationError(AppError):
    def __init__(self, message: str = "Data yang dikirim tidak valid."):
        super().__init__(400, message)


class AuthError(AppError):
    def __init__(self, message: str = "Sesi tidak valid atau telah berakhir."):
        super().__init__(401, message, headers={"WWW-Authenticate": "Bearer"})


class ForbiddenError(AppError):
    def __init__(self, message: str = "Akses ditolak."):
        super().__init__(403, message)


class NotFoundError(AppError):
    def __init__(self, message: str = "Data tidak ditemukan."):
        super().__init__(404, message)


class ConflictError(AppError):
    def __init__(self, message: str = "Data sudah ada."):
        super().__init__(409, message)


class RateLimitError(AppError):
    def __init__(self, message: str, retry_after: int):
        super().__init__(429, message, headers={"Retry-After": str(max(1, retry_after))})


def _json(status_code: int, message: str, headers: dict[str, str] | None = None) -> JSONResponse:
    return JSONResponse(status_code=status_code, content={"error": message}, headers=headers)


def _first_validation_message(errors: list[dict[str, Any]]) -> str:
    """Ubah error Pydantic menjadi satu kalimat ramah pengguna."""
    if not errors:
        return "Data yang dikirim tidak valid."

    error = errors[0]
    location = [str(part) for part in error.get("loc", ()) if part not in ("body", "query", "path")]
    field = location[-1] if location else "data"
    kind = error.get("type", "")

    labels = {
        "username": "Username",
        "password": "Password",
        "invite_code": "Kode pasangan",
        "display_name": "Nama tampilan",
        "title": "Judul",
        "content": "Isi",
        "answer": "Jawaban",
        "category": "Kategori",
        "date": "Tanggal",
        "reveal_date": "Tanggal muncul",
        "url": "Tautan",
        "memory_date": "Tanggal kenangan",
        "photo": "Foto",
        "avatar": "Foto profil",
        "bio": "Info personal",
        "recipient": "Penerima",
        "note": "Catatan",
        "description": "Deskripsi",
        "artist": "Artis",
        "type": "Jenis",
    }
    label = labels.get(field, field.capitalize().replace("_", " "))

    if kind == "missing":
        return f"{label} wajib diisi."
    if kind in {"string_too_short", "too_short"}:
        return f"{label} terlalu pendek."
    if kind in {"string_too_long", "too_long"}:
        return f"{label} terlalu panjang."
    if kind in {"date_parsing", "date_from_datetime_parsing", "date_from_datetime_inexact"}:
        return f"{label} harus berupa tanggal yang valid (YYYY-MM-DD)."
    if kind.startswith("int_") or kind.startswith("float_"):
        return f"{label} harus berupa angka."
    if kind in {"string_type", "int_type", "bool_type", "list_type", "dict_type"}:
        return f"{label} memiliki tipe data yang salah."
    if kind in {"json_invalid", "json_type"}:
        return "Format JSON pada permintaan tidak valid."

    message = str(error.get("msg") or "").replace("Value error, ", "").strip()
    return message or "Data yang dikirim tidak valid."


def register_error_handlers(app: FastAPI) -> None:
    @app.exception_handler(AppError)
    async def _app_error(_: Request, exc: AppError) -> JSONResponse:
        if exc.status_code >= 500:
            logger.exception("AppError 5xx: %s", exc.message)
        return _json(exc.status_code, exc.message, exc.headers)

    @app.exception_handler(RequestValidationError)
    async def _validation_error(_: Request, exc: RequestValidationError) -> JSONResponse:
        return _json(400, _first_validation_message(list(exc.errors())))

    @app.exception_handler(StarletteHTTPException)
    async def _http_error(request: Request, exc: StarletteHTTPException) -> JSONResponse:
        if request.url.path.startswith("/api") and exc.status_code == 404:
            return _json(404, "Endpoint tidak ditemukan.")
        detail = exc.detail if isinstance(exc.detail, str) and exc.detail else GENERIC_ERROR
        headers = getattr(exc, "headers", None) or None
        return _json(exc.status_code, detail, headers)

    @app.exception_handler(Exception)
    async def _unhandled_error(request: Request, exc: Exception) -> JSONResponse:
        logger.exception("Kesalahan tak terduga pada %s %s", request.method, request.url.path)
        return _json(500, GENERIC_ERROR)
