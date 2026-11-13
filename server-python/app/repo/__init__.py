"""Query database yang dipakai bersama beberapa router.

Semua fungsi pembantu di sini WAJIB menyertakan filter `couple_id` supaya data
satu pasangan tidak pernah terbaca oleh pasangan lain.
"""

from .shared import (
    answers_for_question,
    couple_member_count,
    create_couple_with_user,
    fetch_dashboard,
    get_or_create_question,
    image_payload,
    insert_user,
    public_user_by_id,
    serialize_row,
    serialize_rows,
    touch_letter_updated_at,
    user_by_username,
    users_in_couple,
)

__all__ = [
    "answers_for_question",
    "couple_member_count",
    "create_couple_with_user",
    "fetch_dashboard",
    "get_or_create_question",
    "image_payload",
    "insert_user",
    "public_user_by_id",
    "serialize_row",
    "serialize_rows",
    "touch_letter_updated_at",
    "user_by_username",
    "users_in_couple",
]
