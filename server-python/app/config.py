"""Pembacaan konfigurasi dari environment.

Semua nilai dibaca sekali saat modul di-import. `.env` dimuat otomatis bila
ada, sehingga `uvicorn app.main:app` cukup dijalankan tanpa export manual.
"""

from __future__ import annotations

import logging
import os
import sys
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
from urllib.parse import parse_qs, urlparse

from dotenv import load_dotenv

BASE_DIR = Path(__file__).resolve().parent.parent
CLIENT_DIST = BASE_DIR.parent / "client" / "dist"

load_dotenv(BASE_DIR / ".env")

logger = logging.getLogger("olw.config")

_INSECURE_SECRETS = {"our-little-world-dev-secret", "ubah-secret-ini-menjadi-acak-dan-panjang"}


def _as_bool(value: str | None) -> bool:
    return str(value or "").strip().lower() in {"1", "true", "yes", "on"}


def _as_int(value: str | None, default: int) -> int:
    try:
        return int(str(value).strip())
    except (TypeError, ValueError):
        return default


@dataclass(frozen=True, slots=True)
class Settings:
    env: str
    port: int
    jwt_secret: str
    jwt_expires_minutes: int
    database_url: str
    database_ssl: bool
    db_pool_min: int
    db_pool_max: int
    db_command_timeout: float
    client_origins: tuple[str, ...]
    log_level: str
    serve_client_dist: bool
    algorithm: str = "HS256"

    @property
    def is_production(self) -> bool:
        return self.env == "production"

    @property
    def ssl_mode(self) -> str | None:
        """Mode SSL untuk asyncpg (diambil dari sslmode di URL bila ada)."""
        if not self.database_ssl:
            return None
        mode = parse_qs(urlparse(self.database_url).query).get("sslmode", [""])[0]
        return mode or "require"


def _load_settings() -> Settings:
    env = (os.getenv("NODE_ENV") or os.getenv("APP_ENV") or "development").strip().lower()
    production = env == "production"

    secret = (os.getenv("JWT_SECRET") or "").strip()

    if not secret:
        if production:
            raise RuntimeError(
                "JWT_SECRET wajib diisi di produksi. Generate dengan: "
                'python -c "import secrets;print(secrets.token_hex(32))"'
            )
        secret = "dev-only-insecure-secret-do-not-use-in-production"
        logger.warning(
            "JWT_SECRET belum diatur; memakai nilai dev. Jangan dipakai di produksi."
        )
    elif secret in _INSECURE_SECRETS or len(secret) < 32:
        message = "JWT_SECRET terlalu pendek/umum. Gunakan minimal 32 karakter acak."
        if production:
            raise RuntimeError(message)
        logger.warning(message)

    origins = tuple(
        origin.strip().rstrip("/")
        for origin in (os.getenv("CLIENT_ORIGIN") or "http://localhost:5173").split(",")
        if origin.strip()
    )

    return Settings(
        env=env,
        port=_as_int(os.getenv("PORT"), 4000),
        jwt_secret=secret,
        jwt_expires_minutes=max(5, _as_int(os.getenv("JWT_EXPIRES_MINUTES"), 7 * 24 * 60)),
        database_url=(
            os.getenv("DATABASE_URL")
            or "postgresql://postgres:postgres@localhost:5432/our_little_world"
        ).strip(),
        database_ssl=_as_bool(os.getenv("DATABASE_SSL")),
        db_pool_min=max(0, min(_as_int(os.getenv("DB_POOL_MIN"), 1), 10)),
        db_pool_max=max(2, min(_as_int(os.getenv("DB_POOL_MAX"), 5), 20)),
        db_command_timeout=float(_as_int(os.getenv("DB_COMMAND_TIMEOUT"), 15)),
        client_origins=origins,
        log_level=(os.getenv("LOG_LEVEL") or ("INFO" if production else "DEBUG")).upper(),
        serve_client_dist=(
            _as_bool(os.getenv("SERVE_CLIENT")) if os.getenv("SERVE_CLIENT") else True
        ),
    )


@lru_cache(maxsize=1)
def get_settings() -> Settings:
    return _load_settings()


def configure_logging(level: str | None = None) -> None:
    logging.basicConfig(
        level=level or get_settings().log_level,
        format="%(asctime)s %(levelname)-8s %(name)s: %(message)s",
        stream=sys.stdout,
        force=True,
    )
