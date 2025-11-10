// @ts-nocheck -- skip type checking
import * as d_docs_4 from "../content/docs/index.mdx?collection=docs"
import * as d_docs_3 from "../content/docs/getting-started.mdx?collection=docs"
import * as d_docs_2 from "../content/docs/configuration.mdx?collection=docs"
import * as d_docs_1 from "../content/docs/cli.mdx?collection=docs"
import * as d_docs_0 from "../content/docs/builtin-hooks.mdx?collection=docs"
import { _runtime } from "fumadocs-mdx/runtime/next"
import * as _source from "../source.config"
export const docs = _runtime.docs<typeof _source.docs>([{ info: {"path":"builtin-hooks.mdx","fullPath":"content/docs/builtin-hooks.mdx"}, data: d_docs_0 }, { info: {"path":"cli.mdx","fullPath":"content/docs/cli.mdx"}, data: d_docs_1 }, { info: {"path":"configuration.mdx","fullPath":"content/docs/configuration.mdx"}, data: d_docs_2 }, { info: {"path":"getting-started.mdx","fullPath":"content/docs/getting-started.mdx"}, data: d_docs_3 }, { info: {"path":"index.mdx","fullPath":"content/docs/index.mdx"}, data: d_docs_4 }], [{"info":{"path":"meta.json","fullPath":"content/docs/meta.json"},"data":{"title":"Documentation","pages":["index","getting-started","configuration","builtin-hooks","cli"]}}])