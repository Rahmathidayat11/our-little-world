# ---------- Tahap 1: build frontend Vue ----------
FROM node:20-alpine AS client-build
WORKDIR /app
COPY client/package.json client/package-lock.json ./client/
RUN npm --prefix client ci
COPY client ./client
RUN npm --prefix client run build

# ---------- Tahap 2: runtime FastAPI ----------
FROM python:3.12-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PYTHONPATH=/app/server-python \
    PORT=7860

WORKDIR /app

COPY server-python/requirements.txt ./server-python/requirements.txt
RUN pip install --no-cache-dir -r server-python/requirements.txt

COPY server-python ./server-python
COPY --from=client-build /app/client/dist ./client/dist

WORKDIR /app/server-python
EXPOSE 7860

CMD ["sh", "-c", "uvicorn app.main:app --host 0.0.0.0 --port ${PORT:-7860} --proxy-headers --forwarded-allow-ips='*' --no-access-log"]
