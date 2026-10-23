/**
 * Utilitas tautan Spotify (KF-11): mengubah tautan/URI Spotify yang dimasukkan
 * pengguna menjadi URL embed yang bisa diputar langsung di dalam website.
 */

const LINK_PATTERN =
  /(?:open\.spotify\.com\/(?:embed\/)?|spotify:)(track|album|playlist|artist|episode|show)[/:]([A-Za-z0-9]+)/;

/** Mengurai tautan Spotify menjadi { type, id }, atau null bila tidak valid. */
export function parseSpotify(input) {
  if (!input) return null;
  const match = String(input).match(LINK_PATTERN);
  if (!match) return null;
  return { type: match[1], id: match[2] };
}

/** URL embed Spotify untuk iframe, atau string kosong bila tautan tidak valid. */
export function toSpotifyEmbed(input) {
  const parsed = parseSpotify(input);
  return parsed ? `https://open.spotify.com/embed/${parsed.type}/${parsed.id}` : '';
}

/** Tinggi iframe yang nyaman untuk tiap jenis konten Spotify. */
export function spotifyEmbedHeight(input) {
  const parsed = parseSpotify(input);
  if (!parsed) return 152;
  return parsed.type === 'track' || parsed.type === 'episode' ? 152 : 352;
}

export function isValidSpotify(input) {
  return Boolean(parseSpotify(input));
}
