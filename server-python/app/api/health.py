"""Health check & readiness probe."""

from __future__ import annotations

from fastapi import APIRouter, Response, status

from ..db.pool import get_pool

router = APIRouter(tags=["health"])


@router.get("/health")
async def health() -> dict[str, str]:
    return {"status": "ok", "app": "Our Little World"}


@router.get("/ready")
async def ready(response: Response) -> dict[str, object]:
    """Siap menerima trafik hanya bila database dapat dijangkau."""
    try:
        pool = await get_pool()
        await pool.fetchval("SELECT 1")
        return {"status": "ready", "database": "ok"}
    except Exception:  # noqa: BLE001 - readiness tidak boleh melempar
        response.status_code = status.HTTP_503_SERVICE_UNAVAILABLE
        return {"status": "unavailable", "database": "down"}
