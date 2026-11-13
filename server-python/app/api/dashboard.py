"""KF-02 Dashboard: ringkasan halaman utama."""

from __future__ import annotations

from typing import Annotated, Any

from fastapi import APIRouter, Depends

from ..errors import ForbiddenError
from ..middleware.auth import CurrentUser, require_auth
from ..repo.shared import fetch_dashboard

router = APIRouter(tags=["dashboard"])


@router.get("/dashboard")
async def dashboard(user: Annotated[CurrentUser, Depends(require_auth)]) -> dict[str, Any]:
    if user.couple_id is None:
        raise ForbiddenError("Akun ini belum terhubung ke pasangan.")
    return await fetch_dashboard(user.couple_id)
