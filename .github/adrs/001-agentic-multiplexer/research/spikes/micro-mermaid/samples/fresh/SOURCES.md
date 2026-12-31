# Where the fresh blocks come from

**How they were chosen, written down before any block was read.** GitHub's search was asked, for 19 well-known public repositories, how many of their Markdown files hold a Mermaid block. The 12 below had some. The kinds and the contents were not looked at. Repositories of Mermaid itself and of other Mermaid engines were left out, since the library's authors test on those.

**The rule.** In each repository the files that the search finds are sorted by their path. Files are taken from the top until the repository has given 5 blocks or more. Every block of a file taken is kept, of whatever kind. Each repository gives its file at the commit named below.

kubernetes/website, modelcontextprotocol/modelcontextprotocol, backstage/backstage, open-telemetry/opentelemetry.io, argoproj/argo-cd, microsoft/semantic-kernel, dagster-io/dagster, apache/airflow, electron/electron, openai/openai-agents-python, cilium/cilium, pulumi/docs

## The repositories

| Repository | Commit | Licence of the repository | Stars | Files with Mermaid found | Blocks taken |
|---|---|---|---|---|---|
| kubernetes/website | 6f9a3cc0da | CC-BY-4.0 | 5,464 | 7 | 5 |
| modelcontextprotocol/modelcontextprotocol | aa5ff74390 | its own LICENSE file, which GitHub names as none it knows | 10,013 | 12 | 6 |
| backstage/backstage | 61555f3f9f | Apache-2.0 | 35,125 | 4 | 4 |
| open-telemetry/opentelemetry.io | 7298b08a51 | CC-BY-4.0 | 1,018 | 66 | 5 |
| argoproj/argo-cd | cd01919368 | Apache-2.0 | 24,929 | 1 | 1 |
| microsoft/semantic-kernel | f63e0ed871 | MIT | 28,915 | 11 | 5 |
| dagster-io/dagster | 23a6e44cd7 | Apache-2.0 | 16,592 | 8 | 22 |
| apache/airflow | 4a43435405 | Apache-2.0 | 48,079 | 7 | 5 |
| electron/electron | 54b8578b4d | MIT | 124,657 | 2 | 9 |
| openai/openai-agents-python | 9df823344a | MIT | 31,579 | 12 | 6 |
| cilium/cilium | 7fd225f729 | Apache-2.0 | 26,070 | 3 | 7 |
| pulumi/docs | 63b00b92b2 | Apache-2.0 | 179 | 36 | 10 |

Fetched on 2026-12-26. Only the blocks were copied, as they are, less the indent of the fence.

## The blocks

| Block | File and line of the fence |
|---|---|
| `fresh-01-website` | kubernetes/website `content/en/blog/_posts/2023/kmsv2-beta.md`:59 |
| `fresh-02-website` | kubernetes/website `content/en/blog/_posts/2023/kmsv2-beta.md`:86 |
| `fresh-03-website` | kubernetes/website `content/en/blog/_posts/2023/kmsv2-beta.md`:120 |
| `fresh-04-website` | kubernetes/website `content/en/blog/_posts/2023/kmsv2-beta.md`:152 |
| `fresh-05-website` | kubernetes/website `content/en/blog/_posts/2026/image-promoter-rewrite.md`:139 |
| `fresh-06-modelcontextprotocol` | modelcontextprotocol/modelcontextprotocol `blog/content/posts/client_registration/index.md`:24 |
| `fresh-07-modelcontextprotocol` | modelcontextprotocol/modelcontextprotocol `blog/content/posts/client_registration/index.md`:111 |
| `fresh-08-modelcontextprotocol` | modelcontextprotocol/modelcontextprotocol `blog/content/posts/exploring-file-uploads-and-downloads-in-mcp.md`:177 |
| `fresh-09-modelcontextprotocol` | modelcontextprotocol/modelcontextprotocol `blog/content/posts/exploring-file-uploads-and-downloads-in-mcp.md`:254 |
| `fresh-10-modelcontextprotocol` | modelcontextprotocol/modelcontextprotocol `seps/1686-tasks.md`:344 |
| `fresh-11-modelcontextprotocol` | modelcontextprotocol/modelcontextprotocol `seps/1686-tasks.md`:1011 |
| `fresh-12-backstage` | backstage/backstage `docs/features/techdocs/how-to-guides--old.md`:794 |
| `fresh-13-backstage` | backstage/backstage `docs/features/techdocs/how-to-guides.md`:584 |
| `fresh-14-backstage` | backstage/backstage `docs/frontend-system/architecture/36-routes.md`:16 |
| `fresh-15-backstage` | backstage/backstage `docs/overview/architecture-overview.md`:224 |
| `fresh-16-opentelemetry` | open-telemetry/opentelemetry.io `content/bn/docs/demo/architecture.md`:12 |
| `fresh-17-opentelemetry` | open-telemetry/opentelemetry.io `content/bn/docs/demo/architecture.md`:94 |
| `fresh-18-opentelemetry` | open-telemetry/opentelemetry.io `content/bn/docs/demo/architecture.md`:131 |
| `fresh-19-opentelemetry` | open-telemetry/opentelemetry.io `content/en/blog/2023/logs-collection/index.md`:129 |
| `fresh-20-opentelemetry` | open-telemetry/opentelemetry.io `content/en/blog/2023/logs-collection/index.md`:311 |
| `fresh-21-argo-cd` | argoproj/argo-cd `docs/proposals/applicationset-plugin-generator.md`:98 |
| `fresh-22-semantic-kernel` | microsoft/semantic-kernel `docs/decisions/0044-OTel-semantic-convention.md`:56 |
| `fresh-23-semantic-kernel` | microsoft/semantic-kernel `docs/decisions/0047-azure-open-ai-connectors.md`:106 |
| `fresh-24-semantic-kernel` | microsoft/semantic-kernel `docs/decisions/0047-azure-open-ai-connectors.md`:150 |
| `fresh-25-semantic-kernel` | microsoft/semantic-kernel `docs/decisions/0050-updated-vector-store-design.md`:91 |
| `fresh-26-semantic-kernel` | microsoft/semantic-kernel `docs/decisions/0050-updated-vector-store-design.md`:157 |
| `fresh-27-dagster` | dagster-io/dagster `docs/docs/about/contributing-docs/formatting-style.md`:253 |
| `fresh-28-dagster` | dagster-io/dagster `docs/docs/examples/full-pipelines/etl-pipeline/2-add-a-resource.md`:53 |
| `fresh-29-dagster` | dagster-io/dagster `docs/docs/examples/full-pipelines/etl-pipeline/3-data-quality.md`:34 |
| `fresh-30-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:8 |
| `fresh-31-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:45 |
| `fresh-32-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:109 |
| `fresh-33-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:145 |
| `fresh-34-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:175 |
| `fresh-35-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:208 |
| `fresh-36-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:238 |
| `fresh-37-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:292 |
| `fresh-38-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:331 |
| `fresh-39-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:388 |
| `fresh-40-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:421 |
| `fresh-41-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:458 |
| `fresh-42-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:492 |
| `fresh-43-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:538 |
| `fresh-44-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:572 |
| `fresh-45-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:602 |
| `fresh-46-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:641 |
| `fresh-47-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:671 |
| `fresh-48-dagster` | dagster-io/dagster `docs/docs/getting-started/concepts.md`:710 |
| `fresh-49-airflow` | apache/airflow `airflow-core/adr/lang-sdk/0016-mapped-tasks-across-lang-sdks.md`:433 |
| `fresh-50-airflow` | apache/airflow `airflow-core/adr/lang-sdk/0021-retry-policies-across-lang-sdks.md`:266 |
| `fresh-51-airflow` | apache/airflow `airflow-core/adr/lang-sdk/0021-retry-policies-across-lang-sdks.md`:294 |
| `fresh-52-airflow` | apache/airflow `airflow-core/adr/lang-sdk/0022-callback-routing-across-lang-sdks.md`:67 |
| `fresh-53-airflow` | apache/airflow `airflow-core/src/airflow/METRICS.md`:24 |
| `fresh-54-electron` | electron/electron `docs/tutorial/electron-timelines.md`:28 |
| `fresh-55-electron` | electron/electron `docs/tutorial/electron-versioning.md`:35 |
| `fresh-56-electron` | electron/electron `docs/tutorial/electron-versioning.md`:60 |
| `fresh-57-electron` | electron/electron `docs/tutorial/electron-versioning.md`:103 |
| `fresh-58-electron` | electron/electron `docs/tutorial/electron-versioning.md`:128 |
| `fresh-59-electron` | electron/electron `docs/tutorial/electron-versioning.md`:141 |
| `fresh-60-electron` | electron/electron `docs/tutorial/electron-versioning.md`:159 |
| `fresh-61-electron` | electron/electron `docs/tutorial/electron-versioning.md`:184 |
| `fresh-62-electron` | electron/electron `docs/tutorial/electron-versioning.md`:260 |
| `fresh-63-openai-agents-python` | openai/openai-agents-python `docs/ja/sandbox/guide.md`:35 |
| `fresh-64-openai-agents-python` | openai/openai-agents-python `docs/ja/sandbox/guide.md`:376 |
| `fresh-65-openai-agents-python` | openai/openai-agents-python `docs/ja/voice/pipeline.md`:9 |
| `fresh-66-openai-agents-python` | openai/openai-agents-python `docs/ja/voice/quickstart.md`:29 |
| `fresh-67-openai-agents-python` | openai/openai-agents-python `docs/ko/sandbox/guide.md`:35 |
| `fresh-68-openai-agents-python` | openai/openai-agents-python `docs/ko/sandbox/guide.md`:376 |
| `fresh-69-cilium` | cilium/cilium `pkg/bgp/README.md`:41 |
| `fresh-70-cilium` | cilium/cilium `pkg/bgp/README.md`:61 |
| `fresh-71-cilium` | cilium/cilium `pkg/clustermesh/mcsapi/README.md`:42 |
| `fresh-72-cilium` | cilium/cilium `pkg/envoy/xdsnew/design.md`:94 |
| `fresh-73-cilium` | cilium/cilium `pkg/envoy/xdsnew/design.md`:272 |
| `fresh-74-cilium` | cilium/cilium `pkg/envoy/xdsnew/design.md`:345 |
| `fresh-75-cilium` | cilium/cilium `pkg/envoy/xdsnew/design.md`:453 |
| `fresh-76-docs` | pulumi/docs `BLOGGING.md`:241 |
| `fresh-77-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1013 |
| `fresh-78-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1066 |
| `fresh-79-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1111 |
| `fresh-80-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1201 |
| `fresh-81-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1273 |
| `fresh-82-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1306 |
| `fresh-83-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1329 |
| `fresh-84-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1353 |
| `fresh-85-docs` | pulumi/docs `BUILD-AND-DEPLOY.md`:1386 |
