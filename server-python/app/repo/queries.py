"""Kumpulan fragmen SQL bersama.

Dipusatkan agar kolom yang dipilih konsisten antara router dan pengujian, dan
supaya perubahan skema hanya perlu disesuaikan di satu tempat.
"""

from __future__ import annotations

# Kolom pengguna yang aman dikirim ke klien (avatar base64 tidak pernah ikut).
PUBLIC_USER_COLUMNS = (
    "id, username, display_name, bio, created_at, "
    "(avatar IS NOT NULL AND avatar <> '') AS has_avatar"
)

PUBLIC_USER_COLUMNS_U = (
    "u.id, u.username, u.display_name, u.bio, u.created_at, "
    "(u.avatar IS NOT NULL AND u.avatar <> '') AS has_avatar"
)

MEMORY_LIST = """
SELECT m.id, m.user_id, m.title, m.memory_date, m.description, m.created_at,
       (m.photo IS NOT NULL AND m.photo <> '') AS has_photo,
       u.display_name AS author_name,
       (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar
FROM memories m
JOIN users u ON u.id = m.user_id
WHERE m.couple_id = $1
ORDER BY COALESCE(NULLIF(m.memory_date, '')::date, m.created_at::date) DESC, m.id DESC
"""

LETTER_LIST = """
SELECT l.*, u.display_name AS author_name,
       (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar
FROM letters l
JOIN users u ON u.id = l.user_id
WHERE l.couple_id = $1
ORDER BY l.updated_at DESC, l.id DESC
"""

OPEN_WHEN_LIST = """
SELECT o.*, u.display_name AS author_name
FROM open_when o
JOIN users u ON u.id = o.user_id
WHERE o.couple_id = $1
ORDER BY o.category ASC, o.id DESC
"""

ACTIVITY_LIST = """
SELECT a.*, u.display_name AS author_name, d.display_name AS done_by_name
FROM activities a
JOIN users u ON u.id = a.user_id
LEFT JOIN users d ON d.id = a.done_by
WHERE a.couple_id = $1
ORDER BY a.done ASC, a.id DESC
"""

IMPORTANT_DATE_LIST = """
SELECT d.*, u.display_name AS author_name
FROM important_dates d
JOIN users u ON u.id = d.user_id
WHERE d.couple_id = $1
ORDER BY d."date" ASC
"""

SURPRISE_LIST = """
SELECT s.*, u.display_name AS author_name
FROM surprises s
JOIN users u ON u.id = s.user_id
WHERE s.couple_id = $1
ORDER BY s.reveal_date ASC
"""

SONG_LIST = """
SELECT s.*, u.display_name AS added_by
FROM songs s
JOIN users u ON u.id = s.user_id
WHERE s.couple_id = $1
ORDER BY s.id DESC
"""

ANSWERS_FOR_QUESTION = """
SELECT a.*, u.display_name AS author_name,
       (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar
FROM daily_answers a
JOIN users u ON u.id = a.user_id
WHERE a.question_id = $1 AND a.couple_id = $2
ORDER BY a.updated_at ASC
"""
