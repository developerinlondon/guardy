// @ts-nocheck -- skip type checking
import * as d_docs_9 from "../content/docs/scan/index.mdx?collection=docs";
import * as d_docs_8 from "../content/docs/sync/index.mdx?collection=docs";
import * as d_docs_7 from "../content/docs/reference/index.mdx?collection=docs";
import * as d_docs_6 from "../content/docs/hooks/index.mdx?collection=docs";
import * as d_docs_5 from "../content/docs/hooks/builtin-hooks.mdx?collection=docs";
import * as d_docs_4 from "../content/docs/getting-started/index.mdx?collection=docs";
import * as d_docs_3 from "../content/docs/configuration/index.mdx?collection=docs";
import * as d_docs_2 from "../content/docs/developer-guide/index.mdx?collection=docs";
import * as d_docs_1 from "../content/docs/cli-reference/index.mdx?collection=docs";
import * as d_docs_0 from "../content/docs/index.mdx?collection=docs";
import { _runtime } from "fumadocs-mdx/runtime/next";
import * as _source from "../source.config";
export const docs = _runtime.docs<typeof _source.docs>(
  [
    {
      info: { path: "index.mdx", fullPath: "content/docs/index.mdx" },
      data: d_docs_0,
    },
    {
      info: {
        path: "cli-reference/index.mdx",
        fullPath: "content/docs/cli-reference/index.mdx",
      },
      data: d_docs_1,
    },
    {
      info: {
        path: "developer-guide/index.mdx",
        fullPath: "content/docs/developer-guide/index.mdx",
      },
      data: d_docs_2,
    },
    {
      info: {
        path: "configuration/index.mdx",
        fullPath: "content/docs/configuration/index.mdx",
      },
      data: d_docs_3,
    },
    {
      info: {
        path: "getting-started/index.mdx",
        fullPath: "content/docs/getting-started/index.mdx",
      },
      data: d_docs_4,
    },
    {
      info: {
        path: "hooks/builtin-hooks.mdx",
        fullPath: "content/docs/hooks/builtin-hooks.mdx",
      },
      data: d_docs_5,
    },
    {
      info: {
        path: "hooks/index.mdx",
        fullPath: "content/docs/hooks/index.mdx",
      },
      data: d_docs_6,
    },
    {
      info: {
        path: "reference/index.mdx",
        fullPath: "content/docs/reference/index.mdx",
      },
      data: d_docs_7,
    },
    {
      info: { path: "sync/index.mdx", fullPath: "content/docs/sync/index.mdx" },
      data: d_docs_8,
    },
    {
      info: { path: "scan/index.mdx", fullPath: "content/docs/scan/index.mdx" },
      data: d_docs_9,
    },
  ],
  [
    {
      info: { path: "meta.json", fullPath: "content/docs/meta.json" },
      data: {
        title: "Documentation",
        pages: [
          "index",
          "---Getting Started---",
          "getting-started",
          "---Git Hooks---",
          "hooks",
          "---Secret Scanning---",
          "scan",
          "---File Sync---",
          "sync",
          "---Configuration---",
          "configuration",
          "---CLI Reference---",
          "cli-reference",
          "---Developer Guide---",
          "developer-guide",
          "---Reference---",
          "reference",
        ],
      },
    },
  ],
);
