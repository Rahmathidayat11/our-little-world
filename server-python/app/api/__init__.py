"""Router API Our Little World (prefix /api)."""

from fastapi import APIRouter

from . import (
    activities,
    auth,
    daily_question,
    dashboard,
    health,
    important_dates,
    letters,
    memories,
    open_when,
    profile,
    songs,
    surprises,
)

api_router = APIRouter(prefix="/api")

api_router.include_router(health.router)
api_router.include_router(auth.router)
api_router.include_router(dashboard.router)
api_router.include_router(memories.router)
api_router.include_router(letters.router)
api_router.include_router(open_when.router)
api_router.include_router(daily_question.router)
api_router.include_router(activities.router)
api_router.include_router(important_dates.router)
api_router.include_router(surprises.router)
api_router.include_router(songs.router)
api_router.include_router(profile.router)

__all__ = ["api_router"]
