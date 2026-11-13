"""Rate limiter berbasis memori dengan jendela tetap (fixed window).

Cukup untuk aplikasi dua pengguna: hitungan disimpan per kunci (IP atau
IP+username) dan direset otomatis saat jendela berakhir. Penggunaan memori
dibatasi jumlah maksimum entri agar tidak bisa dijadikan bahan serangan.
"""

from __future__ import annotations

import math
import threading
import time
from collections import OrderedDict
from dataclasses import dataclass

from fastapi import Request

from ..errors import RateLimitError


@dataclass(slots=True)
class _Window:
    count: int
    reset_at: float


class SlidingWindowLimiter:
    """Limiter thread-safe (dipakai lintas thread worker uvicorn)."""

    def __init__(
        self,
        *,
        window_seconds: int = 15 * 60,
        max_requests: int = 10,
        max_entries: int = 10_000,
        message: str = "Terlalu banyak percobaan. Coba lagi beberapa saat lagi.",
    ) -> None:
        self.window_seconds = window_seconds
        self.max_requests = max_requests
        self.max_entries = max_entries
        self.message = message
        self._windows: OrderedDict[str, _Window] = OrderedDict()
        self._lock = threading.Lock()

    def reset(self) -> None:
        with self._lock:
            self._windows.clear()

    def _prune(self, now: float) -> None:
        # Bersihkan entri kedaluwarsa; OrderedDict menjaga urutan penyisipan.
        expired = [key for key, window in self._windows.items() if window.reset_at <= now]
        for key in expired:
            self._windows.pop(key, None)

        while len(self._windows) > self.max_entries:
            self._windows.popitem(last=False)

    def hit(self, key: str) -> None:
        """Catat satu percobaan; lempar RateLimitError bila melewati batas."""
        now = time.monotonic()

        with self._lock:
            if len(self._windows) > self.max_entries:
                self._prune(now)

            window = self._windows.get(key)

            if window is None or window.reset_at <= now:
                self._windows[key] = _Window(count=1, reset_at=now + self.window_seconds)
                self._windows.move_to_end(key)
                return

            window.count += 1
            if window.count > self.max_requests:
                retry_after = max(1, math.ceil(window.reset_at - now))
                raise RateLimitError(self.message, retry_after)

            self._windows.move_to_end(key)

    def remaining(self, key: str) -> int:
        now = time.monotonic()
        with self._lock:
            window = self._windows.get(key)
            if window is None or window.reset_at <= now:
                return self.max_requests
            return max(0, self.max_requests - window.count)


# Limiter bersama. Kunci memakai IP + username agar satu penyerang tidak
# mengunci akun korban dari IP berbeda, tetapi brute force tetap terhenti.
login_limiter = SlidingWindowLimiter(window_seconds=15 * 60, max_requests=10)
register_limiter = SlidingWindowLimiter(window_seconds=60 * 60, max_requests=10)
upload_limiter = SlidingWindowLimiter(
    window_seconds=10 * 60,
    max_requests=40,
    message="Terlalu banyak unggahan. Tunggu sebentar lalu coba lagi.",
)


def client_ip(request: Request) -> str:
    """Ambil IP klien dengan menghormati header proxy tepercaya."""
    forwarded = request.headers.get("x-forwarded-for")
    if forwarded:
        return forwarded.split(",")[0].strip()
    real_ip = request.headers.get("x-real-ip")
    if real_ip:
        return real_ip.strip()
    return request.client.host if request.client else "unknown"
