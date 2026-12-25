# HyperspaceDB Dashboard

The web interface of HyperspaceDB: React, TypeScript, Vite and Tailwind CSS. The server binary contains
the built files and serves them on its HTTP port (50050).

## Development

Needs Node.js 22.

```bash
npm ci
npm run dev      # on http://localhost:5173, uses the server on http://localhost:50050
npm run lint
npm test
npm run build    # writes dist/, which the next `cargo build` puts into the server
```

A server refuses browser requests from other addresses. For `npm run dev` start it with
`HS_CORS_ORIGINS=http://localhost:5173`.

`src/pages` has one file per page, `src/lib/api.ts` all requests to the server.

The API key is kept in the local storage of the browser and sent in the `x-api-key` header.

`service/` is not part of the dashboard: it is the [importer](service/README.md) for collections of
other vector databases.
