const BASE_URL = '/api';

/**
 * Wrapper fetch sederhana untuk API Our Little World.
 * Token JWT diambil dari localStorage dan dikirim sebagai Bearer token.
 */
async function request(path, { method = 'GET', body, auth = true } = {}) {
  const headers = { 'Content-Type': 'application/json' };

  if (auth) {
    const token = localStorage.getItem('olw_token');
    if (token) headers.Authorization = `Bearer ${token}`;
  }

  const res = await fetch(`${BASE_URL}${path}`, {
    method,
    headers,
    body: body ? JSON.stringify(body) : undefined,
  });

  let data = null;
  try {
    data = await res.json();
  } catch {
    data = null;
  }

  if (!res.ok) {
    const message = (data && data.error) || `Permintaan gagal (${res.status}).`;
    const error = new Error(message);
    error.status = res.status;

    // Token kedaluwarsa/dicabut: bersihkan sesi agar tidak terjadi loop request
    // yang selalu gagal, lalu kembali ke halaman masuk.
    if (res.status === 401 && auth) {
      localStorage.removeItem('olw_token');
      localStorage.removeItem('olw_user');
      if (!window.location.pathname.startsWith('/login')) {
        window.location.assign('/login');
      }
    }

    throw error;
  }

  return data;
}

export const api = {
  get: (path, opts) => request(path, { ...opts, method: 'GET' }),
  post: (path, body, opts) => request(path, { ...opts, method: 'POST', body }),
  put: (path, body, opts) => request(path, { ...opts, method: 'PUT', body }),
  patch: (path, body, opts) => request(path, { ...opts, method: 'PATCH', body }),
  delete: (path, opts) => request(path, { ...opts, method: 'DELETE' }),
};
