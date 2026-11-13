"""KF-07 Daily Question: pertanyaan harian per pasangan."""

from __future__ import annotations

from typing import Annotated

from fastapi import APIRouter, Depends, Query
from fastapi.responses import JSONResponse

from ..dates import today_iso
from ..db.pool import get_pool
from ..errors import ValidationError
from ..middleware.auth import CurrentUser, require_auth
from ..models import DailyAnswerRequest
from ..repo.shared import answers_for_question, get_or_create_question, serialize_row
from ._helpers import couple_of

router = APIRouter(prefix="/daily-question", tags=["daily-question"])


@router.get("/today")
async def today_question(
    user: Annotated[CurrentUser, Depends(require_auth)],
    date: Annotated[str | None, Query(max_length=10)] = None,
) -> JSONResponse:
    couple_id = couple_of(user)
    question = await get_or_create_question(couple_id, date or today_iso())
    answers = await answers_for_question(int(question["id"]), couple_id)
    my_answer = next((a for a in answers if a.get("user_id") == user.id), None)

    return JSONResponse(
        content={
            "question": serialize_row(question),
            "answers": answers,
            "my_answer": my_answer,
        }
    )


@router.get("/history")
async def question_history(
    user: Annotated[CurrentUser, Depends(require_auth)],
    limit: Annotated[int, Query(ge=1, le=100)] = 30,
) -> JSONResponse:
    couple_id = couple_of(user)
    pool = await get_pool()
    rows = await pool.fetch(
        "SELECT id, question, question_date, created_at FROM daily_questions "
        "WHERE couple_id = $1 ORDER BY question_date DESC LIMIT $2",
        couple_id,
        limit,
    )

    history = []
    for record in rows:
        item = serialize_row(record)
        item["answers"] = await answers_for_question(int(record["id"]), couple_id)
        history.append(item)

    return JSONResponse(content=history)


@router.post("/answer")
async def submit_answer(
    payload: DailyAnswerRequest, user: Annotated[CurrentUser, Depends(require_auth)]
) -> JSONResponse:
    couple_id = couple_of(user)

    answer = payload.answer.strip() if payload.answer else ""
    if not answer:
        raise ValidationError("Jawaban tidak boleh kosong.")

    question = await get_or_create_question(couple_id, payload.date or today_iso())

    pool = await get_pool()
    await pool.execute(
        "INSERT INTO daily_answers (couple_id, question_id, user_id, answer) "
        "VALUES ($1, $2, $3, $4) "
        "ON CONFLICT (question_id, user_id) "
        "DO UPDATE SET answer = EXCLUDED.answer, updated_at = now()",
        couple_id,
        int(question["id"]),
        user.id,
        answer,
    )

    answers = await answers_for_question(int(question["id"]), couple_id)
    return JSONResponse(content={"question": serialize_row(question), "answers": answers})
