"""Request ID + log akses ringkas untuk setiap permintaan API."""

from __future__ import annotations

import logging
import time
import uuid

from starlette.middleware.base import BaseHTTPMiddleware, RequestResponseEndpoint
from starlette.requests import Request
from starlette.responses import Response

logger = logging.getLogger("olw.access")

SKIP_PREFIXES = ("/assets/", "/favicon", "/icons/", "/images/")


class RequestContextMiddleware(BaseHTTPMiddleware):
    async def dispatch(self, request: Request, call_next: RequestResponseEndpoint) -> Response:
        request_id = request.headers.get("x-request-id") or uuid.uuid4().hex
        request.state.request_id = request_id
        started = time.perf_counter()

        try:
            response = await call_next(request)
        except Exception:
            duration = (time.perf_counter() - started) * 1000
            logger.exception(
                "request gagal",
                extra={
                    "request_id": request_id,
                    "path": request.url.path,
                    "ms": round(duration, 1),
                },
            )
            raise

        duration = (time.perf_counter() - started) * 1000
        response.headers["X-Request-ID"] = request_id

        if request.url.path.startswith("/api") and not any(
            request.url.path.startswith(prefix) for prefix in SKIP_PREFIXES
        ):
            logger.info(
                "%s %s -> %s (%.1f ms)",
                request.method,
                request.url.path,
                response.status_code,
                duration,
                extra={"request_id": request_id},
            )

        return response
