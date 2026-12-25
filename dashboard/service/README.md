# hyperspace-import

Copies a collection from another vector database into HyperspaceDB. Needs Node.js 22.18 or later and
nothing else: there is no `npm install` and no build step.

```bash
cd dashboard/service
export HYPERSPACE_API_KEY=...   # key of HyperspaceDB
export SOURCE_API_KEY=...       # key of the source, if it has one

node src/cli.ts qdrant my_collection --url http://localhost:6333 --hyperspace http://localhost:50050
```

| Source | Works through | Remarks |
| :--- | :--- | :--- |
| `qdrant` | REST | Choose one of several named vectors with `--vector` |
| `chroma` | REST v2, v1 before 0.6 | Documents go to the metadata key `document`; `--database tenant/database` |
| `pinecone` | REST | Serverless indexes; `--namespace` |
| `weaviate` | REST | `--namespace` is the tenant, `--vector` a named vector |
| `milvus` | REST v2 (2.4 and later, Zilliz Cloud) | `SOURCE_API_KEY` is a token or `user:password`; `--database` |
| `hyperspace` | HTTP port | Another HyperspaceDB, 4.2.5 or later. For an upgrade it is not needed: the server upgrades its data itself |

`node src/cli.ts --help` lists all options.

## What happens to the data

- **Ids** of HyperspaceDB are 32-bit numbers. Numbers in that range stay. Others (UUIDs, text, larger
  numbers) are replaced by a hash, collisions are resolved, and the old id is kept in the metadata key
  `_source_id`.
- **Metadata**: text, numbers and booleans keep their type. Lists and objects are stored as JSON text.
- **Metric**: cosine, Euclidean, dot product and Manhattan are taken over; `--metric` chooses another.
- **Sparse vectors** and multivectors are not copied.

The importer does not write into a collection that already has points unless you add `--overwrite`. An
interrupted import is repeated the same way: every id gets the same number again. At the end the number
of points is compared with the source. Do not write to the source while it runs.

## Development

```bash
npm ci
npm run check   # types
npm test        # without any database
```

`test/databases.ts` fills running databases with test points, copies and compares them:

```bash
QDRANT_URL=http://localhost:6333 node test/databases.ts qdrant
```

A new source is a class with `inspect()` and `batches()` in `src/sources/`, listed in
`src/sources/index.ts`, and a case in `test/databases.ts`.
