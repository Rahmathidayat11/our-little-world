import app from './app.js';
import { initSchema } from './db.js';

const PORT = process.env.PORT || 4000;

initSchema()
  .then(() => {
    app.listen(PORT, () => {
      console.log(`Our Little World API berjalan di http://localhost:${PORT}`);
    });
  })
  .catch((error) => {
    console.error('[Fatal] Gagal menyiapkan skema database:', error.message);
    process.exit(1);
  });
