"""Model Pydantic untuk validasi input & normalisasi output.

Aturan penting:
- Struktur JSON yang dikirim ke klien HARUS sama dengan backend Node sebelumnya
  (`extra="allow"` + nilai default None) agar frontend Vue tidak perlu diubah.
- Semua input divalidasi ketat (panjang, rentang, pola).
"""

from __future__ import annotations

from datetime import date
from typing import Annotated, Any

from pydantic import (
    BaseModel,
    ConfigDict,
    Field,
    StringConstraints,
    field_validator,
)

from .security import MAX_COUPLE_MEMBERS, MIN_PASSWORD_LENGTH

# ---------------------------------------------------------------- Constraint umum

MAX_TEXT_SHORT = 200
MAX_TEXT_MEDIUM = 2_000
MAX_TEXT_LONG = 20_000
MAX_DATA_URL = 8_000_000  # ± 6 MB biner; frontend sudah mengompres gambar

IMAGE_DATA_URL_PATTERN = (
    r"^data:image/(png|jpe?g|gif|webp|bmp|avif|heic|heif);base64,[A-Za-z0-9+/=\s]+$"
)

Username = Annotated[
    str,
    StringConstraints(
        strip_whitespace=True,
        min_length=3,
        max_length=32,
        pattern=r"^[a-zA-Z0-9._-]+$",
    ),
]
Password = Annotated[str, StringConstraints(min_length=MIN_PASSWORD_LENGTH, max_length=128)]
ShortText = Annotated[
    str, StringConstraints(strip_whitespace=True, min_length=1, max_length=MAX_TEXT_SHORT)
]
MediumText = Annotated[
    str, StringConstraints(strip_whitespace=True, min_length=1, max_length=MAX_TEXT_MEDIUM)
]
LongText = Annotated[
    str, StringConstraints(strip_whitespace=True, min_length=1, max_length=MAX_TEXT_LONG)
]
OptionalShort = Annotated[str, StringConstraints(strip_whitespace=True, max_length=MAX_TEXT_SHORT)]
OptionalLong = Annotated[str, StringConstraints(strip_whitespace=True, max_length=MAX_TEXT_LONG)]


class ApiModel(BaseModel):
    """Model keluaran: mempertahankan kolom tambahan dari database apa adanya."""

    model_config = ConfigDict(extra="allow", from_attributes=True)


class InputModel(BaseModel):
    model_config = ConfigDict(extra="ignore", str_strip_whitespace=True)


# ----------------------------------------------------------------------- Output


class UserProfile(ApiModel):
    id: int
    username: str
    display_name: str
    bio: str | None = None
    created_at: Any = None
    has_avatar: bool = False


class PartnerPublic(UserProfile):
    pass


class MemoryItem(ApiModel):
    id: int
    user_id: int
    title: str
    memory_date: str | None = None
    description: str | None = None
    has_photo: bool = False
    created_at: Any = None


class LetterItem(ApiModel):
    id: int
    user_id: int
    title: str
    recipient: str | None = None
    content: str
    favorite: int = 0
    created_at: Any = None
    updated_at: Any = None


class OpenWhenItem(ApiModel):
    id: int
    user_id: int
    category: str
    title: str
    content: str
    created_at: Any = None


class DailyQuestionItem(ApiModel):
    id: int
    question: str
    question_date: str
    created_at: Any = None


class DailyAnswerItem(ApiModel):
    id: int
    question_id: int
    user_id: int
    answer: str
    created_at: Any = None
    updated_at: Any = None


class ActivityItem(ApiModel):
    id: int
    user_id: int
    title: str
    description: str | None = None
    done: int = 0
    done_by: int | None = None
    done_at: str | None = None
    created_at: Any = None


class ImportantDateItem(ApiModel):
    id: int
    user_id: int
    title: str
    date: str
    type: str = "lainnya"
    recurring: int = 1
    note: str | None = None
    created_at: Any = None


class SurpriseItem(ApiModel):
    id: int
    user_id: int
    title: str
    content: str | None = None
    reveal_date: str
    created_at: Any = None
    revealed: bool = False


class SongItem(ApiModel):
    id: int
    user_id: int
    title: str
    artist: str | None = None
    url: str
    created_at: Any = None


class CoupleInfo(ApiModel):
    code: str
    member_count: int
    max_members: int = MAX_COUPLE_MEMBERS
    connected: bool


class MessageResponse(ApiModel):
    message: str


# ------------------------------------------------------------------------ Auth


class RegisterRequest(InputModel):
    username: Username
    password: Password
    display_name: OptionalShort | None = None
    invite_code: str = Field(min_length=4, max_length=64)

    @field_validator("invite_code")
    @classmethod
    def _clean_code(cls, value: str) -> str:
        cleaned = "".join(value.upper().split())
        if not cleaned:
            raise ValueError("Kode pasangan wajib diisi.")
        return cleaned


class LoginRequest(InputModel):
    username: Username
    password: Annotated[str, StringConstraints(min_length=1, max_length=128)]


class SessionResponse(ApiModel):
    token: str
    user: UserProfile
    joined_existing: bool | None = None


class MeResponse(ApiModel):
    user: UserProfile


# --------------------------------------------------------------------- Profile


class UpdateProfileRequest(InputModel):
    display_name: OptionalShort | None = None
    avatar: str | None = Field(default=None, max_length=MAX_DATA_URL)
    bio: OptionalLong | None = None

    @field_validator("avatar")
    @classmethod
    def _validate_avatar(cls, value: str | None) -> str | None:
        if value is None or value == "":
            return value
        import re

        if not re.match(IMAGE_DATA_URL_PATTERN, value, flags=re.DOTALL):
            raise ValueError("Format foto profil tidak dikenali.")
        return value


# -------------------------------------------------------------------- Memories


class MemoryCreateRequest(InputModel):
    title: ShortText
    memory_date: str | None = None
    description: OptionalLong | None = None
    photo: str | None = Field(default=None, max_length=MAX_DATA_URL)

    @field_validator("memory_date", "photo")
    @classmethod
    def _validate(cls, value: str | None, info: Any) -> str | None:
        return _validate_date_or_image(value, info.field_name)


class MemoryUpdateRequest(InputModel):
    title: ShortText | None = None
    memory_date: str | None = None
    description: OptionalLong | None = None
    photo: str | None = Field(default=None, max_length=MAX_DATA_URL)

    @field_validator("memory_date", "photo")
    @classmethod
    def _validate(cls, value: str | None, info: Any) -> str | None:
        return _validate_date_or_image(value, info.field_name, allow_empty=True)


# --------------------------------------------------------------------- Letters


class LetterCreateRequest(InputModel):
    title: ShortText
    recipient: OptionalShort | None = None
    content: LongText


class LetterUpdateRequest(InputModel):
    title: ShortText | None = None
    recipient: OptionalShort | None = None
    content: LongText | None = None
    favorite: bool | int | None = None


# ------------------------------------------------------------------- Open When


class OpenWhenCreateRequest(InputModel):
    category: ShortText
    title: ShortText
    content: LongText


class OpenWhenUpdateRequest(InputModel):
    category: ShortText | None = None
    title: ShortText | None = None
    content: LongText | None = None


# --------------------------------------------------------------- Daily Question


class DailyAnswerRequest(InputModel):
    answer: MediumText
    date: str | None = None

    @field_validator("date")
    @classmethod
    def _validate_date(cls, value: str | None) -> str | None:
        return _validate_iso_date(value)


# ------------------------------------------------------------------ Activities


class ActivityCreateRequest(InputModel):
    title: ShortText
    description: OptionalLong | None = None


class ActivityUpdateRequest(InputModel):
    title: ShortText | None = None
    description: OptionalLong | None = None


# ------------------------------------------------------------- Important Dates


class ImportantDateCreateRequest(InputModel):
    title: ShortText
    date: str
    type: OptionalShort | None = None
    recurring: bool | int | None = None
    note: OptionalLong | None = None

    @field_validator("date")
    @classmethod
    def _validate_date(cls, value: str) -> str:
        parsed = _validate_iso_date(value)
        if parsed is None:
            raise ValueError("Tanggal wajib diisi.")
        return parsed


class ImportantDateUpdateRequest(InputModel):
    title: ShortText | None = None
    date: str | None = None
    type: OptionalShort | None = None
    recurring: bool | int | None = None
    note: OptionalLong | None = None

    @field_validator("date")
    @classmethod
    def _validate_date(cls, value: str | None) -> str | None:
        return _validate_iso_date(value)


# ------------------------------------------------------------------- Surprises


class SurpriseCreateRequest(InputModel):
    title: ShortText
    content: LongText
    reveal_date: str

    @field_validator("reveal_date")
    @classmethod
    def _validate_date(cls, value: str) -> str:
        parsed = _validate_iso_date(value)
        if parsed is None:
            raise ValueError("Tanggal muncul wajib diisi.")
        return parsed


class SurpriseUpdateRequest(InputModel):
    title: ShortText | None = None
    content: LongText | None = None
    reveal_date: str | None = None

    @field_validator("reveal_date")
    @classmethod
    def _validate_date(cls, value: str | None) -> str | None:
        return _validate_iso_date(value)


# ------------------------------------------------------------------------ Songs


class SongCreateRequest(InputModel):
    url: str = Field(min_length=5, max_length=MAX_TEXT_MEDIUM)
    title: OptionalShort | None = None
    artist: OptionalShort | None = None

    @field_validator("url")
    @classmethod
    def _validate_url(cls, value: str) -> str:
        candidate = value.strip()
        if not candidate.startswith(("http://", "https://")):
            raise ValueError("Tautan harus dimulai dengan http:// atau https://")
        from urllib.parse import urlparse

        if not urlparse(candidate).netloc:
            raise ValueError("Tautan tidak valid.")
        return candidate


# ---------------------------------------------------------------------- Helpers


def _validate_iso_date(value: str | None) -> str | None:
    if value is None:
        return None
    candidate = str(value).strip()
    if not candidate:
        return None
    try:
        return date.fromisoformat(candidate[:10]).isoformat()
    except ValueError as exc:
        raise ValueError("Tanggal harus berformat YYYY-MM-DD.") from exc


def _validate_date_or_image(
    value: str | None, field: str, *, allow_empty: bool = False
) -> str | None:
    if value is None:
        return None

    candidate = str(value).strip()
    if not candidate:
        return "" if allow_empty else None

    if field == "photo":
        import re

        if not re.match(IMAGE_DATA_URL_PATTERN, candidate, flags=re.DOTALL):
            raise ValueError("Format foto tidak dikenali. Gunakan data URL gambar.")
        return candidate

    return _validate_iso_date(candidate)


def dump(model: BaseModel) -> dict[str, Any]:
    """Serialisasi model ke dict JSON-ready."""
    return model.model_dump(mode="json", exclude_none=False)


__all__ = [
    "ActivityCreateRequest",
    "ActivityItem",
    "ActivityUpdateRequest",
    "ApiModel",
    "CoupleInfo",
    "DailyAnswerItem",
    "DailyAnswerRequest",
    "DailyQuestionItem",
    "ImportantDateCreateRequest",
    "ImportantDateItem",
    "ImportantDateUpdateRequest",
    "LetterCreateRequest",
    "LetterItem",
    "LetterUpdateRequest",
    "LoginRequest",
    "MeResponse",
    "MemoryCreateRequest",
    "MemoryItem",
    "MemoryUpdateRequest",
    "MessageResponse",
    "OpenWhenCreateRequest",
    "OpenWhenItem",
    "OpenWhenUpdateRequest",
    "PartnerPublic",
    "RegisterRequest",
    "SessionResponse",
    "SongCreateRequest",
    "SongItem",
    "SurpriseCreateRequest",
    "SurpriseItem",
    "SurpriseUpdateRequest",
    "UpdateProfileRequest",
    "UserProfile",
    "dump",
]
