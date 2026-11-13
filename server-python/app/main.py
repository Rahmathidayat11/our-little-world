"""Aplikasi FastAPI: konfigurasi middleware, router, dan penyajian frontend.

Kontrak API identik dengan backend Node sebelumnya sehingga frontend Vue tidak
perlu diubah: path `/api/...`, nama field JSON, dan perilaku token sama.
"""

from __future__ import annotations

import logging
from collections.abc import AsyncIterator
from contextlib import asynccontextmanager

from fastapi import FastAPI, Request
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import FileResponse, JSONResponse
from starlette.responses import Response

from .api import api_router
from .config import CLIENT_DIST, Settings, configure_logging, get_settings
from .errors import register_error_handlers
from .middleware.request_context import RequestContextMiddleware
from .middleware.security_headers import SecurityHeadersMiddleware

logger = logging.getLogger("olw.main")

MAX_BODY_BYTES = 12 * 1024 * 1024  # sedikit di atas limit 10mb milik Node


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncIterator[None]:
    settings = get_settings()
    configure_logging(settings.log_level)
    logger.info("Menjalankan Our Little World API (env=%s)", settings.env)

    from .db import shutdown_database, startup_database

    await startup_database()
    try:
        yield
    finally:
        await shutdown_database()
        logger.info("Server berhenti dengan bersih.")


def _add_middlewares(app: FastAPI, settings: Settings) -> None:
    """Urutan penting: middleware terakhir ditambahkan = paling luar."""

    @app.middleware("http")
    async def _limit_body(request: Request, call_next):  # type: ignore[no-untyped-def]
        """Tolak body terlalu besar lebih awal (setara `express.json({limit:'10mb'})`)."""
        length = request.headers.get("content-length")
        if length is not None:
            try:
                if int(length) > MAX_BODY_BYTES:
                    return JSONResponse(
                        status_code=413, content={"error": "Data yang dikirim terlalu besar."}
                    )
            except ValueError:
                return JSONResponse(
                    status_code=400, content={"error": "Header Content-Length tidak valid."}
                )
        return await call_next(request)

    app.add_middleware(
        CORSMiddleware,
        allow_origins=list(settings.client_origins),
        allow_credentials=True,
        allow_methods=["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"],
        allow_headers=["Authorization", "Content-Type", "X-Request-ID"],
        expose_headers=["X-Request-ID", "Retry-After"],
        max_age=600,
    )
    app.add_middleware(SecurityHeadersMiddleware)
    app.add_middleware(RequestContextMiddleware)


def _mount_frontend(app: FastAPI) -> None:
    """Sajikan hasil build frontend (client/dist) bila tersedia."""
    index_file = CLIENT_DIST / "index.html"
    if not index_file.is_file():
        logger.info("client/dist tidak ditemukan; hanya API yang disajikan.")
        return

    from fastapi.staticfiles import StaticFiles

    assets = CLIENT_DIST / "assets"
    if assets.is_dir():
        app.mount("/assets", StaticFiles(directory=assets), name="assets")

    @app.get("/{full_path:path}", include_in_schema=False)
    async def spa_fallback(full_path: str, request: Request) -> Response:
        if full_path.startswith("api"):
            return JSONResponse(status_code=404, content={"error": "Endpoint tidak ditemukan."})

        # File statis lain (favicon, manifest, gambar) disajikan apa adanya.
        candidate = (CLIENT_DIST / full_path).resolve()
        if full_path and candidate.is_file() and CLIENT_DIST in candidate.parents:
            return FileResponse(candidate)

        return FileResponse(index_file, headers={"Cache-Control": "no-cache"})

    logger.info("Menyajikan client/dist dari %s", CLIENT_DIST)


def create_app() -> FastAPI:
    settings = get_settings()
    configure_logging(settings.log_level)

    app = FastAPI(
        title="Our Little World API",
        version="1.0.0",
        docs_url=None if settings.is_production else "/docs",
        redoc_url=None,
        openapi_url=None if settings.is_production else "/openapi.json",
        lifespan=lifespan,
    )

    _add_middlewares(app, settings)
    register_error_handlers(app)
    app.include_router(api_router)

    if settings.serve_client_dist:
        _mount_frontend(app)

    return app


app = create_app()


__all__ = ["app", "create_app"]
