import app from '../server/src/app.js';
import { initSchema } from '../server/src/db.js';

let schemaReady = null;

// Skema dibuat sekali per instance serverless (aman dipanggil berulang
// karena memakai CREATE TABLE IF NOT EXISTS).
export default async function handler(req, res) {
  if (!schemaReady) {
    schemaReady = initSchema().catch((error) => {
      schemaReady = null;
      throw error;
    });
  }
  await schemaReady;
  return app(req, res);
}
