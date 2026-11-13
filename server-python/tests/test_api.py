"""Uji integrasi API terhadap PostgreSQL sungguhan.

Cakupan: registrasi/login, isolasi data antar pasangan, CRUD semua modul,
keamanan akses gambar, pertanyaan harian per pasangan, dan header keamanan.
"""

from __future__ import annotations

import os
import uuid

import asyncpg
import pytest
import pytest_asyncio
from httpx import ASGITransport, AsyncClient

from tests.conftest import BASE_URL, TEST_DB_NAME, database_url

pytestmark = [pytest.mark.db, pytest.mark.asyncio(loop_scope="module")]

ADMIN_URL = BASE_URL
TEST_DB = TEST_DB_NAME


@pytest_asyncio.fixture(scope="module")
async def prepared_db():
    """Buat database uji kosong, lalu jalankan skema lewat lifespan aplikasi."""
    admin = await asyncpg.connect(ADMIN_URL)
    try:
        await admin.execute(f'DROP DATABASE IF EXISTS "{TEST_DB}" WITH (FORCE)')
        await admin.execute(f'CREATE DATABASE "{TEST_DB}"')
    finally:
        await admin.close()

    os.environ["DATABASE_URL"] = database_url(BASE_URL, TEST_DB)

    # Muat ulang config & pool agar memakai database uji.
    import app.config as config_module

    config_module.get_settings.cache_clear()

    from app import db as db_module
    from app.main import create_app

    test_app = create_app()
    async with test_app.router.lifespan_context(test_app):
        yield test_app

    await db_module.shutdown_database()


@pytest_asyncio.fixture
async def client(prepared_db):
    transport = ASGITransport(app=prepared_db)
    async with AsyncClient(transport=transport, base_url="http://test") as http_client:
        yield http_client


# ------------------------------------------------------------------- Pembantu


async def _bootstrap_couple(client: AsyncClient, prefix: str | None = None) -> dict:
    """Buat pasangan lewat helper internal, kembalikan kode & akun pertama."""
    from app.repo.shared import create_couple_with_user
    from app.security import hash_password

    tag = prefix or uuid.uuid4().hex[:8]
    username = f"u{tag}"
    password = "password-kuat-123"
    couple_id, user_id, code = await create_couple_with_user(
        username=username,
        password_hash=hash_password(password),
        display_name=f"Pengguna {tag}",
    )
    login = await client.post("/api/auth/login", json={"username": username, "password": password})
    assert login.status_code == 200, login.text
    return {
        "code": code,
        "username": username,
        "password": password,
        "couple_id": couple_id,
        "user_id": user_id,
        "token": login.json()["token"],
    }


def _auth(token: str) -> dict[str, str]:
    return {"Authorization": f"Bearer {token}"}


# ----------------------------------------------------------------------- Auth


async def test_health(client: AsyncClient) -> None:
    response = await client.get("/api/health")
    assert response.status_code == 200
    assert response.json()["status"] == "ok"


async def test_alur_registrasi_dan_login(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)

    partner_name = "p" + uuid.uuid4().hex[:8]
    register = await client.post(
        "/api/auth/register",
        json={
            "username": partner_name,
            "password": "password-kuat-456",
            "invite_code": dunia["code"].lower(),
            "display_name": "Pasangan",
        },
    )
    assert register.status_code == 201, register.text
    body = register.json()
    assert body["token"]
    assert body["user"]["username"] == partner_name
    assert body["joined_existing"] is True

    me = await client.get("/api/auth/me", headers=_auth(body["token"]))
    assert me.status_code == 200
    assert me.json()["user"]["username"] == partner_name


async def test_kode_pasangan_salah_ditolak(client: AsyncClient) -> None:
    response = await client.post(
        "/api/auth/register",
        json={"username": "salahkode", "password": "password-123", "invite_code": "LOVE-XXXXXX"},
    )
    assert response.status_code == 403
    assert response.json()["error"] == "Kode pasangan salah."


async def test_kode_pasangan_penuh_ditolak(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    for _ in range(1):
        await client.post(
            "/api/auth/register",
            json={
                "username": "a" + uuid.uuid4().hex[:8],
                "password": "password-123",
                "invite_code": dunia["code"],
            },
        )

    penuh = await client.post(
        "/api/auth/register",
        json={
            "username": "c" + uuid.uuid4().hex[:8],
            "password": "password-123",
            "invite_code": dunia["code"],
        },
    )
    assert penuh.status_code == 403
    assert "hanya untuk dua orang" in penuh.json()["error"]


async def test_username_duplikat_ditolak(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    response = await client.post(
        "/api/auth/register",
        json={
            "username": dunia["username"].upper(),
            "password": "password-123",
            "invite_code": dunia["code"],
        },
    )
    assert response.status_code == 409


async def test_login_salah_dan_tanpa_token(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)

    salah = await client.post(
        "/api/auth/login", json={"username": dunia["username"], "password": "bukan-password"}
    )
    assert salah.status_code == 401
    assert salah.json()["error"] == "Username atau password salah."

    tanpa = await client.get("/api/dashboard")
    assert tanpa.status_code == 401
    assert "Token" in tanpa.json()["error"]


async def test_password_terlalu_pendek_ditolak_saat_daftar(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    response = await client.post(
        "/api/auth/register",
        json={
            "username": "x" + uuid.uuid4().hex[:8],
            "password": "123",
            "invite_code": dunia["code"],
        },
    )
    assert response.status_code == 400
    assert "Password" in response.json()["error"]


# ------------------------------------------------------------ Isolasi pasangan


async def test_data_tidak_bocor_antar_pasangan(client: AsyncClient) -> None:
    dunia_a = await _bootstrap_couple(client)
    dunia_b = await _bootstrap_couple(client)

    dibuat = await client.post(
        "/api/memories",
        headers=_auth(dunia_a["token"]),
        json={"title": "Rahasia A", "description": "hanya untuk A"},
    )
    assert dibuat.status_code == 201, dibuat.text
    memory_id = dibuat.json()["id"]

    daftar_b = await client.get("/api/memories", headers=_auth(dunia_b["token"]))
    assert daftar_b.status_code == 200
    assert daftar_b.json() == []

    detail_b = await client.get(f"/api/memories/{memory_id}", headers=_auth(dunia_b["token"]))
    assert detail_b.status_code == 404

    hapus_b = await client.delete(f"/api/memories/{memory_id}", headers=_auth(dunia_b["token"]))
    assert hapus_b.status_code == 404


# ---------------------------------------------------------------- CRUD modul


async def test_crud_kenangan_dengan_foto(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    headers = _auth(dunia["token"])

    foto = "data:image/png;base64,aGVsbG8td29ybGQ="
    created = await client.post(
        "/api/memories",
        headers=headers,
        json={"title": "Liburan", "memory_date": "2024-02-14", "photo": foto},
    )
    assert created.status_code == 201, created.text
    memory = created.json()
    assert memory["has_photo"] is True
    assert "photo" not in memory

    listing = await client.get("/api/memories", headers=headers)
    assert listing.json()[0]["author_name"] == "Pengguna " + dunia["username"][1:]

    photo_response = await client.get(
        f"/api/memories/{memory['id']}/photo", headers=headers
    )
    assert photo_response.status_code == 200
    assert photo_response.content == b"hello-world"
    assert "immutable" in photo_response.headers["cache-control"]

    updated = await client.put(
        f"/api/memories/{memory['id']}", headers=headers, json={"title": "Liburan Baru"}
    )
    assert updated.status_code == 200
    assert updated.json()["title"] == "Liburan Baru"

    deleted = await client.delete(f"/api/memories/{memory['id']}", headers=headers)
    assert deleted.status_code == 200


async def test_crud_surat_dan_favorit(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    headers = _auth(dunia["token"])

    created = await client.post(
        "/api/letters", headers=headers, json={"title": "Untukmu", "content": "Aku sayang kamu"}
    )
    assert created.status_code == 201
    letter_id = created.json()["id"]

    favorit = await client.put(f"/api/letters/{letter_id}", headers=headers, json={"favorite": 1})
    assert favorit.json()["favorite"] == 1

    daftar = await client.get("/api/letters", headers=headers)
    assert daftar.json()[0]["author_name"].startswith("Pengguna")

    hapus = await client.delete(f"/api/letters/{letter_id}", headers=headers)
    assert hapus.json()["message"] == "Surat dihapus."


async def test_open_when_aktivitas_tanggal_kejutan_lagu(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    headers = _auth(dunia["token"])

    open_when = await client.post(
        "/api/open-when",
        headers=headers,
        json={"category": "Rindu", "title": "Buka saat rindu", "content": "Aku di sini"},
    )
    assert open_when.status_code == 201
    assert open_when.json()["category"] == "rindu"

    aktivitas = await client.post(
        "/api/activities", headers=headers, json={"title": "Nonton bareng"}
    )
    assert aktivitas.status_code == 201
    activity_id = aktivitas.json()["id"]

    toggle = await client.patch(f"/api/activities/{activity_id}/toggle", headers=headers)
    assert toggle.json()["done"] == 1
    assert toggle.json()["done_at"].endswith("Z")

    daftar_aktivitas = await client.get("/api/activities", headers=headers)
    assert daftar_aktivitas.json()[0]["done_by_name"]

    tanggal = await client.post(
        "/api/important-dates",
        headers=headers,
        json={"title": "Jadian", "date": "2023-01-01", "type": "jadian"},
    )
    assert tanggal.status_code == 201
    assert tanggal.json()["date"] == "2023-01-01"

    tanggal_buruk = await client.post(
        "/api/important-dates", headers=headers, json={"title": "Salah", "date": "bukan-tanggal"}
    )
    assert tanggal_buruk.status_code == 400

    masa_depan = "2999-12-31"
    kejutan = await client.post(
        "/api/surprises",
        headers=headers,
        json={"title": "Rahasia", "content": "Sssst", "reveal_date": masa_depan},
    )
    assert kejutan.status_code == 201

    daftar_kejutan = await client.get("/api/surprises", headers=headers)
    assert daftar_kejutan.json()[0]["revealed"] is False
    assert daftar_kejutan.json()[0]["content"] is None

    lagu = await client.post(
        "/api/songs",
        headers=headers,
        json={"url": "https://open.spotify.com/track/abc", "title": "Lagu Kita"},
    )
    assert lagu.status_code == 201

    lagu_buruk = await client.post(
        "/api/songs", headers=headers, json={"url": "bukan tautan"}
    )
    assert lagu_buruk.status_code == 400

    daftar_lagu = await client.get("/api/songs", headers=headers)
    assert daftar_lagu.json()[0]["added_by"].startswith("Pengguna")


# ------------------------------------------------------------ Pertanyaan harian


async def test_pertanyaan_harian_terpisah_per_pasangan(client: AsyncClient) -> None:
    dunia_a = await _bootstrap_couple(client)
    dunia_b = await _bootstrap_couple(client)
    tanggal = "2024-03-03"

    jawab_a = await client.post(
        "/api/daily-question/answer",
        headers=_auth(dunia_a["token"]),
        json={"answer": "Jawaban A", "date": tanggal},
    )
    assert jawab_a.status_code == 200

    hari_b = await client.get(
        f"/api/daily-question/today?date={tanggal}", headers=_auth(dunia_b["token"])
    )
    assert hari_b.status_code == 200
    assert hari_b.json()["answers"] == []
    assert hari_b.json()["my_answer"] is None

    hari_a = await client.get(
        f"/api/daily-question/today?date={tanggal}", headers=_auth(dunia_a["token"])
    )
    assert len(hari_a.json()["answers"]) == 1
    assert hari_a.json()["my_answer"]["answer"] == "Jawaban A"

    riwayat = await client.get("/api/daily-question/history", headers=_auth(dunia_a["token"]))
    assert riwayat.status_code == 200
    assert any(item["question_date"] == tanggal for item in riwayat.json())

    kosong = await client.post(
        "/api/daily-question/answer", headers=_auth(dunia_a["token"]), json={"answer": "   "}
    )
    assert kosong.status_code == 400


# -------------------------------------------------------------- Profil & lain


async def test_profil_dan_avatar(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    headers = _auth(dunia["token"])

    profil = await client.get("/api/profile", headers=headers)
    assert profil.json()["username"] == dunia["username"]
    assert profil.json()["has_avatar"] is False

    avatar = "data:image/png;base64,YXZhdGFy"
    updated = await client.put(
        "/api/profile", headers=headers, json={"display_name": "Baru", "avatar": avatar}
    )
    assert updated.status_code == 200, updated.text
    assert updated.json()["display_name"] == "Baru"
    assert updated.json()["has_avatar"] is True

    gambar = await client.get(
        f"/api/profile/users/{dunia['user_id']}/avatar", params={"token": dunia["token"]}
    )
    assert gambar.status_code == 200
    assert gambar.content == b"avatar"

    pasangan = await client.get("/api/profile/couple", headers=headers)
    assert pasangan.json()["code"] == dunia["code"]
    assert pasangan.json()["max_members"] == 2

    anggota = await client.get("/api/profile/users", headers=headers)
    assert len(anggota.json()) == 1


async def test_dashboard_ringkasan(client: AsyncClient) -> None:
    dunia = await _bootstrap_couple(client)
    headers = _auth(dunia["token"])

    await client.post("/api/memories", headers=headers, json={"title": "Satu"})
    await client.post("/api/letters", headers=headers, json={"title": "Dua", "content": "isi"})

    dashboard = await client.get("/api/dashboard", headers=headers)
    assert dashboard.status_code == 200
    body = dashboard.json()
    assert body["counts"]["memories"] == 1
    assert body["counts"]["letters"] == 1
    assert len(body["partners"]) == 1
    assert len(body["today"]) == 10


async def test_header_keamanan_dan_404_api(client: AsyncClient) -> None:
    response = await client.get("/api/health")
    assert response.headers["x-content-type-options"] == "nosniff"
    assert response.headers["x-frame-options"] == "DENY"
    assert response.headers["cache-control"] == "no-store"
    assert response.headers["x-request-id"]

    tidak_ada = await client.get("/api/tidak-ada")
    assert tidak_ada.status_code == 404
    assert tidak_ada.json()["error"] == "Endpoint tidak ditemukan."


async def test_body_terlalu_besar_ditolak(client: AsyncClient) -> None:
    besar = "a" * (13 * 1024 * 1024)
    response = await client.post(
        "/api/auth/login",
        content=besar,
        headers={"Content-Type": "application/json"},
    )
    assert response.status_code == 413
