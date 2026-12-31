# The 85 fresh blocks, ours beside the library

Other people wrote these, and our engine had not seen them. **It drew 25 the first time, and the library 60.** After mending what was small ours draws 71. Those 46 pictures say "after mending", and they do not count for the test. What I think of each is in [the table](out/fresh/CHECK.md), and what it means is in [FRESH.md](FRESH.md).

The library's pictures use ph view's dark colours, as in its own trial. [Where each block is from](samples/fresh/SOURCES.md).

## fresh-01-website

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-01-website, by our engine after mending](out/fresh-after/fresh-01-website.png)

**The library, merman**

![fresh-01-website, by merman](out/fresh-merman/fresh-01-website.png)

**The source**

```text
%%{init:{"theme":"neutral", "sequence": {"mirrorActors":true},
    "themeVariables": {
        "actorBkg":"royalblue",
        "actorTextColor":"white"
}}}%%

sequenceDiagram
    participant user
    participant kube_api_server
    participant kms_plugin
    participant external_kms
    alt Generate DEK at startup
        Note over kube_api_server,external_kms: Refer to Generate Data Encryption Key (DEK) diagram for details
    end
    user->>kube_api_server: create/update resource that's to be encrypted
    kube_api_server->>kube_api_server: encrypt resource with DEK
    kube_api_server->>etcd: store encrypted object
```

## fresh-02-website

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-02-website, by our engine after mending](out/fresh-after/fresh-02-website.png)

**The library, merman**

![fresh-02-website, by merman](out/fresh-merman/fresh-02-website.png)

**The source**

```text
%%{init:{"theme":"neutral", "sequence": {"mirrorActors":true},
    "themeVariables": {
        "actorBkg":"royalblue",
        "actorTextColor":"white"
}}}%%

sequenceDiagram
    participant user
    participant kube_api_server
    participant kms_plugin
    participant external_kms
    participant etcd
    user->>kube_api_server: get/list resource that's encrypted
    kube_api_server->>etcd: get encrypted resource
    etcd->>kube_api_server: encrypted resource
    alt Encrypted DEK not in cache
        kube_api_server->>kms_plugin: decrypt request
        kms_plugin->>external_kms: decrypt DEK with remote KEK
        external_kms->>kms_plugin: decrypted DEK
        kms_plugin->>kube_api_server: return decrypted DEK
        kube_api_server->>kube_api_server: cache decrypted DEK
    end
    kube_api_server->>kube_api_server: decrypt resource with DEK
    kube_api_server->>user: return decrypted resource
```

## fresh-03-website

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-03-website, by our engine after mending](out/fresh-after/fresh-03-website.png)

**The library, merman**

![fresh-03-website, by merman](out/fresh-merman/fresh-03-website.png)

**The source**

```text
%%{init:{"theme":"neutral", "sequence": {"mirrorActors":true},
    "themeVariables": {
        "actorBkg":"royalblue",
        "actorTextColor":"white"
}}}%%

sequenceDiagram
    participant kube_api_server
    participant kms_plugin
    participant external_kms
    alt Generate DEK at startup
        Note over kube_api_server,external_kms: Refer to Generate Data Encryption Key (DEK) diagram for details
    end
    loop every minute (or every 10s if error or unhealthy)
        kube_api_server->>kms_plugin: status request
        kms_plugin->>external_kms: validate remote KEK
        external_kms->>kms_plugin: KEK status
        kms_plugin->>kube_api_server: return status response <br/> {"healthz": "ok", key_id: "<remote KEK ID>", "version": "v2beta1"}
        alt KEK rotation detected (key_id changed), rotate DEK
            Note over kube_api_server,external_kms: Refer to Generate Data Encryption Key (DEK) diagram for details
        end
    end
```

## fresh-04-website

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-04-website, by our engine after mending](out/fresh-after/fresh-04-website.png)

**The library, merman**

![fresh-04-website, by merman](out/fresh-merman/fresh-04-website.png)

**The source**

```text
%%{init:{"theme":"neutral", "sequence": {"mirrorActors":true},
    "themeVariables": {
        "actorBkg":"royalblue",
        "actorTextColor":"white"
}}}%%

sequenceDiagram
    participant kube_api_server
    participant kms_plugin
    participant external_kms
        kube_api_server->>kube_api_server: generate DEK
        kube_api_server->>kms_plugin: encrypt request
        kms_plugin->>external_kms: encrypt DEK with remote KEK
        external_kms->>kms_plugin: encrypted DEK
        kms_plugin->>kube_api_server: return encrypt response <br/> {"ciphertext": "<encrypted DEK>", key_id: "<remote KEK ID>", "annotations": {}}
```

## fresh-05-website

**Ours**

![fresh-05-website, by our engine](out/fresh/fresh-05-website.png)

**The library, merman**

![fresh-05-website, by merman](out/fresh-merman/fresh-05-website.png)

**The source**

```text
graph LR
    Setup --> Plan --> Provenance --> Validate --> Promote --> Sign --> Attest
```

## fresh-06-modelcontextprotocol

**Ours**

![fresh-06-modelcontextprotocol, by our engine](out/fresh/fresh-06-modelcontextprotocol.png)

**The library, merman**

![fresh-06-modelcontextprotocol, by merman](out/fresh-merman/fresh-06-modelcontextprotocol.png)

**The source**

```text
sequenceDiagram
   participant Client
   participant User
   participant AuthServer as Authorization Server
   participant Resource as Resource Server

   Client->>User: 1. Redirect to authorization server
   User->>AuthServer: Navigate to auth URL
   AuthServer->>User: 2. Display consent screen
   User->>AuthServer: Approve access
   AuthServer->>Client: 3. Redirect with authorization code
   Client->>AuthServer: 4. Exchange code for access token
   AuthServer-->>Client: Access token (saved)
   Client->>Resource: 5. Request with access token
   Resource-->>Client: Protected resource
```

## fresh-07-modelcontextprotocol

**Ours**

![fresh-07-modelcontextprotocol, by our engine](out/fresh/fresh-07-modelcontextprotocol.png)

**The library, merman**

![fresh-07-modelcontextprotocol, by merman](out/fresh-merman/fresh-07-modelcontextprotocol.png)

**The source**

```text
sequenceDiagram
   participant Client
   participant AuthServer
   participant MetadataURL

   Client->>AuthServer: Authorization request (client_id=https://app.com/oauth.json)
   AuthServer->>MetadataURL: GET https://app.com/oauth.json
   MetadataURL-->>AuthServer: {name: "App", redirect_uris: [...]}
   AuthServer->>Client: Show consent screen & continue flow
```

## fresh-08-modelcontextprotocol

**Ours**

![fresh-08-modelcontextprotocol, by our engine](out/fresh/fresh-08-modelcontextprotocol.png)

**The library, merman**

![fresh-08-modelcontextprotocol, by merman](out/fresh-merman/fresh-08-modelcontextprotocol.png)

**The source**

```text
sequenceDiagram
    participant M as Model
    participant H as Host and client
    participant S as MCP server
    participant T as Target

    M->>H: Call save_to_folder
    Note over H: User or operator policy approves sending the file
    H->>S: tools/call with file metadata
    alt Server rejects the file
        S-->>H: Result with isError: true
    else Server accepts the file
        S-->>H: upload_required with uploads and requestState
        H->>T: PUT or POST file bytes
        T-->>H: 2xx
        H->>S: tools/call with same arguments and requestState
        Note over S: Confirm with storage that the bytes arrived
        Note over S: Finalize if needed, then run the tool
        S-->>H: Tool result
    end
    H-->>M: Result, with no target
```

## fresh-09-modelcontextprotocol

**Ours**

![fresh-09-modelcontextprotocol, by our engine](out/fresh/fresh-09-modelcontextprotocol.png)

**The library, merman**

![fresh-09-modelcontextprotocol, by merman](out/fresh-merman/fresh-09-modelcontextprotocol.png)

**The source**

```text
sequenceDiagram
    participant M as Model
    participant H as Host and client
    participant S as MCP server
    participant T as Target

    M->>H: Call export_orders
    H->>S: tools/call
    S-->>H: Result with download target in _meta
    opt Client wants the file and policy permits
        H->>T: GET
        T-->>H: 200 or 206 with bytes
    end
    H-->>M: Result, with no target
```

## fresh-10-modelcontextprotocol

**Ours**, after mending. The first time ours did not draw this: a note on a state.

![fresh-10-modelcontextprotocol, by our engine after mending](out/fresh-after/fresh-10-modelcontextprotocol.png)

**The library, merman**

![fresh-10-modelcontextprotocol, by merman](out/fresh-merman/fresh-10-modelcontextprotocol.png)

**The source**

```text
stateDiagram-v2
    [*] --> submitted

    submitted --> working
    submitted --> terminal

    working --> input_required
    working --> terminal

    input_required --> working
    input_required --> terminal

    terminal --> [*]

    note right of terminal
        Terminal states:
        • completed
        • failed
        • cancelled
        • unknown
    end note
```

## fresh-11-modelcontextprotocol

**Ours**, after mending. The first time ours did not draw this: the message `-)`.

![fresh-11-modelcontextprotocol, by our engine after mending](out/fresh-after/fresh-11-modelcontextprotocol.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `signal-marker`.

**The source**

```text
sequenceDiagram
    participant C as Client
    participant S as Server

    Note over C,S: Client Creates Parent Task
    C->>S: tools/call "deploy_application"<br/>_meta: {taskId: "deploy-123"}
    S--)C: notifications/tasks/created

    C->>S: tasks/get (taskId: "deploy-123")
    S->>C: status: working

    Note over S: Server determines subtasks needed

    Note over C,S: Server Responds with Subtask Requirements
    C->>S: tasks/get (taskId: "deploy-123")
    S->>C: status: working<br/>childTasks: [{<br/>  taskId: "build-456",<br/>  toolName: "run_build",<br/>  arguments: {...}<br/>}, {<br/>  taskId: "test-789",<br/>  toolName: "run_tests",<br/>  arguments: {...}<br/>}]

    Note over C: Client initiates subtasks

    C->>S: tools/call "run_build"<br/>_meta: {taskId: "build-456", parentTaskId: "deploy-123"}
    S--)C: notifications/tasks/created

    C->>S: tools/call "run_tests"<br/>_meta: {taskId: "test-789", parentTaskId: "deploy-123"}
    S--)C: notifications/tasks/created

    Note over C: Client polls subtasks

    C->>S: tasks/get (taskId: "build-456")
    S->>C: status: completed

    C->>S: tasks/get (taskId: "test-789")
    S->>C: status: completed

    Note over S: All subtasks complete, parent continues

    C->>S: tasks/get (taskId: "deploy-123")
    S->>C: status: completed

    C->>S: tasks/result (taskId: "deploy-123")
    S->>C: Deployment complete
```

## fresh-12-backstage

**Ours**, after mending. The first time ours did not draw this: the message `-)`.

![fresh-12-backstage, by our engine after mending](out/fresh-after/fresh-12-backstage.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `signal-marker`.

**The source**

```text
sequenceDiagram
Alice->>John: Hello John, how are you?
John-->>Alice: Great!
Alice-)John: See you later!
```

## fresh-13-backstage

**Ours**, after mending. The first time ours did not draw this: the message `-)`.

![fresh-13-backstage, by our engine after mending](out/fresh-after/fresh-13-backstage.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `signal-marker`.

**The source**

```text
sequenceDiagram
Alice->>John: Hello John, how are you?
John-->>Alice: Great!
Alice-)John: See you later!
```

## fresh-14-backstage

**Ours**

![fresh-14-backstage, by our engine](out/fresh/fresh-14-backstage.png)

**The library, merman**

![fresh-14-backstage, by merman](out/fresh-merman/fresh-14-backstage.png)

**The source**

```text
flowchart LR
  A["Plugin page"] -->|"useRouteRef"| B["ExternalRouteRef"]
  B -->|"bound at app startup"| C["Target RouteRef"]
  C -->|"mount path resolved at runtime"| D["Concrete URL"]
  D --> A
```

## fresh-15-backstage

**Ours**, after mending. The first time ours did not draw this: `accTitle`.

![fresh-15-backstage, by our engine after mending](out/fresh-after/fresh-15-backstage.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-literal-label`.

**The source**

```text
flowchart TD
  accTitle: Package placement decision
  accDescr: Decision flow for choosing which plugin package should contain new code.
  start["In what plugin package should I put my code?"] --> public{"Is the new addition public API?<br/>i.e. exported from the package"}
  public -- No --> local["Put it in the package<br/>that uses it"]
  public -- Yes --> audience{"Is the export supposed<br/>to be used by other plugins or just app/backend packages?"}
  audience -- "Only app/backend" --> plugin["Put it in the frontend or backend plugin package"]
  audience -- "Yes, used by other plugins" --> environments{"Should the export be<br/>usable by both Node.js and browser packages?"}
  environments -- No --> split["Put frontend exports in &lt;plugin&gt;-react, and backend exports in &lt;plugin&gt;-node"]
  environments -- Yes --> common["Add it to &lt;plugin&gt;-common, but be sure to support both Node.js and web environments"]
```

## fresh-16-opentelemetry

**Ours**, after mending. The first time ours did not draw this: `a:::class`.

![fresh-16-opentelemetry, by our engine after mending](out/fresh-after/fresh-16-opentelemetry.png)

**The library, merman**

![fresh-16-opentelemetry, by merman](out/fresh-merman/fresh-16-opentelemetry.png)

**The source**

```text
graph TD
subgraph Service Diagram
accounting(Accounting):::dotnet
ad(Ad):::java
cache[(Cache<br/>&#40Valkey&#41)]
cart(Cart):::dotnet
checkout(Checkout):::golang
currency(Currency):::cpp
email(Email):::ruby
flagd(Flagd):::golang
flagd-ui(Flagd-ui):::typescript
fraud-detection(Fraud Detection):::kotlin
frontend(Frontend):::typescript
frontend-proxy(Frontend Proxy <br/>&#40Envoy&#41):::cpp
image-provider(Image Provider <br/>&#40nginx&#41):::cpp
load-generator([Load Generator]):::python
payment(Payment):::javascript
product-catalog(Product Catalog):::golang
quote(Quote):::php
recommendation(Recommendation):::python
shipping(Shipping):::rust
queue[(queue<br/>&#40Kafka&#41)]:::java
react-native-app(React Native App):::typescript

ad ---->|gRPC| flagd

checkout -->|gRPC| currency
checkout -->|gRPC| cart
checkout -->|TCP| queue

cart --> cache
cart -->|gRPC| flagd

checkout -->|gRPC| payment
checkout --->|HTTP| email
checkout -->|gRPC| product-catalog
checkout -->|HTTP| shipping

fraud-detection -->|gRPC| flagd

frontend -->|gRPC| ad
frontend -->|gRPC| currency
frontend -->|gRPC| cart
frontend -->|gRPC| checkout
frontend -->|HTTP| shipping
frontend ---->|gRPC| recommendation
frontend -->|gRPC| product-catalog

frontend-proxy -->|gRPC| flagd
frontend-proxy -->|HTTP| frontend
frontend-proxy -->|HTTP| flagd-ui
frontend-proxy -->|HTTP| image-provider

payment -->|gRPC| flagd

queue -->|TCP| accounting
queue -->|TCP| fraud-detection

recommendation -->|gRPC| flagd
recommendation -->|gRPC| product-catalog

shipping -->|HTTP| quote

Internet -->|HTTP| frontend-proxy
load-generator -->|HTTP| frontend-proxy
react-native-app -->|HTTP| frontend-proxy
end

classDef dotnet fill:#178600,color:white;
classDef cpp fill:#f34b7d,color:white;
classDef golang fill:#00add8,color:black;
classDef java fill:#b07219,color:white;
classDef javascript fill:#f1e05a,color:black;
classDef kotlin fill:#560ba1,color:white;
classDef php fill:#4f5d95,color:white;
classDef python fill:#3572A5,color:white;
classDef ruby fill:#701516,color:white;
classDef rust fill:#dea584,color:black;
classDef typescript fill:#e98516,color:black;
```

## fresh-17-opentelemetry

**Ours**, after mending. The first time ours did not draw this: `a:::class`.

![fresh-17-opentelemetry, by our engine after mending](out/fresh-after/fresh-17-opentelemetry.png)

**The library, merman**

![fresh-17-opentelemetry, by merman](out/fresh-merman/fresh-17-opentelemetry.png)

**The source**

```text
graph TD
subgraph Service Legend
  dotnetsvc(.NET):::dotnet
  cppsvc(C++):::cpp
  golangsvc(Go):::golang
  javasvc(Java):::java
  javascriptsvc(JavaScript):::javascript
  kotlinsvc(Kotlin):::kotlin
  phpsvc(PHP):::php
  pythonsvc(Python):::python
  rubysvc(Ruby):::ruby
  rustsvc(Rust):::rust
  typescriptsvc(TypeScript):::typescript
end

classDef dotnet fill:#178600,color:white;
classDef cpp fill:#f34b7d,color:white;
classDef golang fill:#00add8,color:black;
classDef java fill:#b07219,color:white;
classDef javascript fill:#f1e05a,color:black;
classDef kotlin fill:#560ba1,color:white;
classDef php fill:#4f5d95,color:white;
classDef python fill:#3572A5,color:white;
classDef ruby fill:#701516,color:white;
classDef rust fill:#dea584,color:black;
classDef typescript fill:#e98516,color:black;
```

## fresh-18-opentelemetry

**Ours**

Ours does not draw this: the shape `[/ /]` is not read.

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-cluster-style`.

**The source**

```text
graph TB
subgraph tdf[Telemetry Data Flow]
    subgraph subgraph_padding [ ]
        style subgraph_padding fill:none,stroke:none;
        %% padding to stop the titles clashing
        subgraph od[OpenTelemetry Demo]
        ms(Microservice)
        end

        ms -.->|"OTLP<br/>gRPC"| oc-grpc
        ms -.->|"OTLP<br/>HTTP POST"| oc-http

        subgraph oc[OTel Collector]
            style oc fill:#97aef3,color:black;
            oc-grpc[/"OTLP Receiver<br/>listening on<br/>grpc://localhost:4317"/]
            oc-http[/"OTLP Receiver<br/>listening on <br/>localhost:4318<br/>"/]
            oc-proc(Processors)
            oc-prom[/"OTLP HTTP Exporter"/]
            oc-otlp[/"OTLP Exporter"/]

            oc-grpc --> oc-proc
            oc-http --> oc-proc

            oc-proc --> oc-prom
            oc-proc --> oc-otlp
        end

        oc-prom -->|"localhost:9090/api/v1/otlp"| pr-sc
        oc-otlp -->|gRPC| ja-col

        subgraph pr[Prometheus]
            style pr fill:#e75128,color:black;
            pr-sc[/"Prometheus OTLP Write Receiver"/]
            pr-tsdb[(Prometheus TSDB)]
            pr-http[/"Prometheus HTTP<br/>listening on<br/>localhost:9090"/]

            pr-sc --> pr-tsdb
            pr-tsdb --> pr-http
        end

        pr-b{{"Browser<br/>Prometheus UI"}}
        pr-http ---->|"localhost:9090/graph"| pr-b

        subgraph ja[Jaeger]
            style ja fill:#60d0e4,color:black;
            ja-col[/"Jaeger Collector<br/>listening on<br/>grpc://jaeger:4317"/]
            ja-db[(Jaeger DB)]
            ja-http[/"Jaeger HTTP<br/>listening on<br/>localhost:16686"/]

            ja-col --> ja-db
            ja-db --> ja-http
        end

        subgraph gr[Grafana]
            style gr fill:#f8b91e,color:black;
            gr-srv["Grafana Server"]
            gr-http[/"Grafana HTTP<br/>listening on<br/>localhost:3000"/]

            gr-srv --> gr-http
        end

        pr-http --> |"localhost:9090/api"| gr-srv
        ja-http --> |"localhost:16686/api"| gr-srv

        ja-b{{"Browser<br/>Jaeger UI"}}
        ja-http ---->|"localhost:16686/search"| ja-b

        gr-b{{"Browser<br/>Grafana UI"}}
        gr-http -->|"localhost:3000/dashboard"| gr-b
    end
end
```

## fresh-19-opentelemetry

**Ours**

![fresh-19-opentelemetry, by our engine](out/fresh/fresh-19-opentelemetry.png)

**The library, merman**

![fresh-19-opentelemetry, by merman](out/fresh-merman/fresh-19-opentelemetry.png)

**The source**

```text
flowchart LR
    app["python main.py"] -->  logfile["exgru.log"]
    logfile["exgru.log"] -->  otelcol["OTel collector"]
    otelcol["OTel collector"] -->  stdout["stdout"]
```

## fresh-20-opentelemetry

**Ours**

![fresh-20-opentelemetry, by our engine](out/fresh/fresh-20-opentelemetry.png)

**The library, merman**

![fresh-20-opentelemetry, by merman](out/fresh-merman/fresh-20-opentelemetry.png)

**The source**

```text
flowchart LR
    app["python main.py"]-- OTLP --> otelcol["OTel collector"]
    otelcol["OTel collector"] -->  stdout["stdout"]
```

## fresh-21-argo-cd

**Ours**

![fresh-21-argo-cd, by our engine](out/fresh/fresh-21-argo-cd.png)

**The library, merman**

![fresh-21-argo-cd, by merman](out/fresh-merman/fresh-21-argo-cd.png)

**The source**

```text
sequenceDiagram
    alt generator is plugin
    Generator->>K8S: Get configmap {configMapRef}
    K8S-->>Generator: (url,token)
    Generator->>Plugin endpoint: POST {url}/v1/generator.getParams<br/>Authorization: Bearer {token}<br/>Content-Type: application/json<br/>{params}
    Plugin endpoint-->>Generator: []map{string}interface{}
    end 
```

## fresh-22-semantic-kernel

**Ours**

Ours does not draw this: it is a block-beta diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has block diagrams switched off.

**The source**

```text
block-beta
columns 1
    Models
    blockArrowId1<["&nbsp;&nbsp;&nbsp;"]>(y)
    block:Clients
        columns 3
        ConnectorTypeClientA["Instrumented client SDK<br>(i.e. Azure OpenAI client)"]
        ConnectorTypeClientB["Un-instrumented Client SDK"]
        ConnectorTypeClientC["Custom client on REST API<br>(i.e. HuggingFaceClient)"]
    end
    Connectors["AI Connectors"]
    blockArrowId2<["&nbsp;&nbsp;&nbsp;"]>(y)
    SemanticKernel["Semantic Kernel"]
    block:Kernel
        Function
        Planner
        Agent
    end
```

## fresh-23-semantic-kernel

**Ours**

![fresh-23-semantic-kernel, by our engine](out/fresh/fresh-23-semantic-kernel.png)

**The library, merman**

![fresh-23-semantic-kernel, by merman](out/fresh-merman/fresh-23-semantic-kernel.png)

**The source**

```text
graph TD
    A[SemanticKernel.Connectors.OpenAI] --> B[OpenAI 2.0.0-beta.*]
    A --> C[Azure.OpenAI 1.0.0-beta.17]
    D[SemanticKernel.Connectors.AzureOpenAI] --> E[Azure.AI.OpenAI 2.0.0-beta.*]
```

## fresh-24-semantic-kernel

**Ours**

![fresh-24-semantic-kernel, by our engine](out/fresh/fresh-24-semantic-kernel.png)

**The library, merman**

![fresh-24-semantic-kernel, by merman](out/fresh-merman/fresh-24-semantic-kernel.png)

**The source**

```text
graph TD
    D[SemanticKernel.Connectors.AzureOpenAI] --> E[Azure.AI.OpenAI 2.0.0-beta.*]
    E --> B[OpenAI 2.0.0-beta.*]
    A[SemanticKernel.Connectors.OpenAI] --> B[OpenAI 2.0.0-beta.*]
```

## fresh-25-semantic-kernel

**Ours**

Ours does not draw this: it is a classDiagram diagram, a kind it does not read.

**The library, merman**

The library does not draw this: its list of shapes does not hold `class-html-label`.

**The source**

```text
---
title: SK Collection/Index and record management
---
classDiagram
    note for IVectorRecordStore "Can manage records for any scenario"
    note for IVectorCollectionCreate "Can create collections and\nindexes"
    note for IVectorCollectionNonSchema "Can retrieve/delete any collections and\nindexes"

    namespace SKAbstractions{
        class IVectorCollectionCreate{
            <<interface>>
            +CreateCollection
        }

        class IVectorCollectionNonSchema{
            <<interface>>
            +GetCollectionNames
            +CollectionExists
            +DeleteCollection
        }

        class IVectorRecordStore~TModel~{
            <<interface>>
            +Upsert(TModel record) string
            +UpsertBatch(TModel record) string
            +Get(string key) TModel
            +GetBatch(string[] keys) TModel[]
            +Delete(string key)
            +DeleteBatch(string[] keys)
        }
    }

    namespace AzureAIMemory{
        class AzureAISearchVectorCollectionCreate{
        }

        class AzureAISearchVectorCollectionNonSchema{
        }

        class AzureAISearchVectorRecordStore{
        }
    }

    namespace RedisMemory{
        class RedisVectorCollectionCreate{
        }

        class RedisVectorCollectionNonSchema{
        }

        class RedisVectorRecordStore{
        }
    }

    IVectorCollectionCreate <|-- AzureAISearchVectorCollectionCreate
    IVectorCollectionNonSchema <|-- AzureAISearchVectorCollectionNonSchema
    IVectorRecordStore <|-- AzureAISearchVectorRecordStore

    IVectorCollectionCreate <|-- RedisVectorCollectionCreate
    IVectorCollectionNonSchema <|-- RedisVectorCollectionNonSchema
    IVectorRecordStore <|-- RedisVectorRecordStore
```

## fresh-26-semantic-kernel

**Ours**

Ours does not draw this: it is a classDiagram diagram, a kind it does not read.

**The library, merman**

The library does not draw this: its list of shapes does not hold `class-html-label`.

**The source**

```text
---
title: Chat History Break Glass
---
classDiagram
    note for IVectorRecordStore "Can manage records\nfor any scenario"
    note for IVectorCollectionCreate "Can create collections\nan dindexes"
    note for IVectorCollectionNonSchema "Can retrieve/delete any\ncollections and indexes"
    note for CustomerHistoryVectorCollectionCreate "Creates history collections and indices\nusing Customer requirements"
    note for CustomerHistoryVectorRecordStore "Decorator class for IVectorRecordStore that maps\nbetween the customer model to our model"

    namespace SKAbstractions{
        class IVectorCollectionCreate{
            <<interface>>
            +CreateCollection
        }

        class IVectorCollectionNonSchema{
            <<interface>>
            +GetCollectionNames
            +CollectionExists
            +DeleteCollection
        }

        class IVectorRecordStore~TModel~{
            <<interface>>
            +Upsert(TModel record) string
            +Get(string key) TModel
            +Delete(string key) string
        }

        class ISemanticTextMemory{
            <<interface>>
            +SaveInformationAsync()
            +SaveReferenceAsync()
            +GetAsync()
            +DeleteAsync()
            +SearchAsync()
            +GetCollectionsAsync()
        }
    }

    namespace CustomerProject{
        class CustomerHistoryModel{
            +string text
            +float[] vector
            +Dictionary~string, string~ properties
        }

        class CustomerHistoryVectorCollectionCreate{
            +CreateCollection
        }

        class CustomerHistoryVectorRecordStore{
            -IVectorRecordStore~CustomerHistoryModel~ _store
            +Upsert(ChatHistoryModel record) string
            +Get(string key) ChatHistoryModel
            +Delete(string key) string
        }
    }

    namespace SKCore{
        class SemanticTextMemory{
            -IVectorRecordStore~ChatHistoryModel~ _VectorRecordStore
            -IMemoryCollectionService _collectionsService
            -ITextEmbeddingGenerationService _embeddingGenerationService
        }

        class ChatHistoryPlugin{
            -ISemanticTextMemory memory
        }

        class ChatHistoryModel{
            +string message
            +float[] embedding
            +Dictionary~string, string~ metadata
        }
    }

    IVectorCollectionCreate <|-- CustomerHistoryVectorCollectionCreate

    IVectorRecordStore <|-- CustomerHistoryVectorRecordStore
    IVectorRecordStore <.. CustomerHistoryVectorRecordStore
    CustomerHistoryModel <.. CustomerHistoryVectorRecordStore
    ChatHistoryModel <.. CustomerHistoryVectorRecordStore

    ChatHistoryModel <.. SemanticTextMemory
    IVectorRecordStore <.. SemanticTextMemory
    IVectorCollectionCreate <.. SemanticTextMemory

    ISemanticTextMemory <.. ChatHistoryPlugin
```

## fresh-27-dagster

**Ours**

![fresh-27-dagster, by our engine](out/fresh/fresh-27-dagster.png)

**The library, merman**

![fresh-27-dagster, by merman](out/fresh-merman/fresh-27-dagster.png)

**The source**

```text
flowchart LR
    Start --> Stop
```

## fresh-28-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-28-dagster, by our engine after mending](out/fresh-after/fresh-28-dagster.png)

**The library, merman**

![fresh-28-dagster, by merman](out/fresh-merman/fresh-28-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style DuckDB fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Asset -.-> Resource
    Resource -.-> DuckDB
```

## fresh-29-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-29-dagster, by our engine after mending](out/fresh-after/fresh-29-dagster.png)

**The library, merman**

![fresh-29-dagster, by merman](out/fresh-merman/fresh-29-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style DuckDB fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Asset -.-> Resource
    AssetCheck["Asset Check"] -.-> Resource
    Resource -.-> DuckDB
```

## fresh-30-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-30-dagster, by our engine after mending](out/fresh-after/fresh-30-dagster.png)

**The library, merman**

![fresh-30-dagster, by merman](out/fresh-merman/fresh-30-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph TD

    subgraph DagsterObjects[Dagster Objects]
      Asset
      AssetCheck[Asset Check]
      AutomationCondition[Automation Condition]
      Executor
      Graph
      IOManager[IO Manager]
      Job
      Op
      Resource
      Schedule
      Sensor
    end

    Component ==> DagsterObjects[Dagster Objects]
    DagsterObjects ==> Definitions
    Definitions ==> CodeLocation[Code Location]
```

## fresh-31-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-31-dagster, by our engine after mending](out/fresh-after/fresh-31-dagster.png)

**The library, merman**

![fresh-31-dagster, by merman](out/fresh-merman/fresh-31-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Config fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Partition fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Schedule fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Sensor fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style IOManager fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Resource fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style AssetCheck fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style AssetSpec fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Component fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Component -.-> Asset
    AssetCheck[Asset Check] -.-> Asset
    AssetSpec[Asset Spec] -.-> Asset
    Config -.-> Asset
    Partition -.-> Asset
    Resource -.-> Asset
    IOManager -.-> Asset

    Asset(Asset)

    Asset -.-> Job
    Asset -.-> Schedule
    Asset -.-> Sensor
    Asset ==> Definitions
```

## fresh-32-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-32-dagster, by our engine after mending](out/fresh-after/fresh-32-dagster.png)

**The library, merman**

![fresh-32-dagster, by merman](out/fresh-merman/fresh-32-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Component fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    AssetCheck(Asset Check)

    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Component -.-> AssetCheck
    AssetCheck -.-> Asset
    AssetCheck ==> Definitions
```

## fresh-33-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-33-dagster, by our engine after mending](out/fresh-after/fresh-33-dagster.png)

**The library, merman**

![fresh-33-dagster, by merman](out/fresh-merman/fresh-33-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    AssetSpec(Asset Spec)

    AssetSpec -.-> Asset
```

## fresh-34-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-34-dagster, by our engine after mending](out/fresh-after/fresh-34-dagster.png)

**The library, merman**

![fresh-34-dagster, by merman](out/fresh-merman/fresh-34-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style AssetCheck fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    AutomationCondition(Automation Condition)

    AutomationCondition -.-> Asset
    AutomationCondition -.-> AssetCheck[Asset Check]
```

## fresh-35-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-35-dagster, by our engine after mending](out/fresh-after/fresh-35-dagster.png)

**The library, merman**

![fresh-35-dagster, by merman](out/fresh-merman/fresh-35-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    CodeLocation(Code Location)

    Definitions ==> CodeLocation
```

## fresh-36-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-36-dagster, by our engine after mending](out/fresh-after/fresh-36-dagster.png)

**The library, merman**

![fresh-36-dagster, by merman](out/fresh-merman/fresh-36-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style AssetCheck fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Resource fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Schedule fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Sensor fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Component(Component)

    Component -.-> Asset
    Component -.-> AssetCheck[Asset Check]
    Component -.-> Job
    Component -.-> Resource
    Component -.-> Schedule
    Component -.-> Sensor

    Asset ==> Definitions
    AssetCheck ==> Definitions
    Job ==> Definitions
    Resource ==> Definitions
    Schedule ==> Definitions
    Sensor ==> Definitions
```

## fresh-37-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-37-dagster, by our engine after mending](out/fresh-after/fresh-37-dagster.png)

**The library, merman**

![fresh-37-dagster, by merman](out/fresh-merman/fresh-37-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    Config(Config)

    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Schedule fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Sensor fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Config -.-> Asset
    Config -.-> Job
    Config -.-> Schedule
    Config -.-> Sensor
```

## fresh-38-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-38-dagster, by our engine after mending](out/fresh-after/fresh-38-dagster.png)

**The library, merman**

![fresh-38-dagster, by merman](out/fresh-merman/fresh-38-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Schedule fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Sensor fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style IOManager fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Resource fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style AssetCheck fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style CodeLocation fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px


    Asset -.-> Definitions
    AssetCheck[Asset Check] -.-> Definitions
    IOManager[IO Manager] -.-> Definitions
    Job -.-> Definitions
    Resource -.-> Definitions
    Schedule -.-> Definitions
    Sensor -.-> Definitions

    Definitions(Definitions)

    Definitions ==> CodeLocation
```

## fresh-39-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-39-dagster, by our engine after mending](out/fresh-after/fresh-39-dagster.png)

**The library, merman**

![fresh-39-dagster, by merman](out/fresh-merman/fresh-39-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style CodeLocation fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Executor(Executor)

    Executor ==> CodeLocation[Code Location]
    Executor -.-> Job
```

## fresh-40-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-40-dagster, by our engine after mending](out/fresh-after/fresh-40-dagster.png)

**The library, merman**

![fresh-40-dagster, by merman](out/fresh-merman/fresh-40-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Config fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Op fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Graph(Graph)

    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Config -.-> Graph
    Op ==> Graph
    Graph ==> Job
```

## fresh-41-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-41-dagster, by our engine after mending](out/fresh-after/fresh-41-dagster.png)

**The library, merman**

![fresh-41-dagster, by merman](out/fresh-merman/fresh-41-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    IOManager(IO Manager)

    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    IOManager -.-> Asset
    IOManager ==> Definitions
```

## fresh-42-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-42-dagster, by our engine after mending](out/fresh-after/fresh-42-dagster.png)

**The library, merman**

![fresh-42-dagster, by merman](out/fresh-merman/fresh-42-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Graph fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Config fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Schedule fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Sensor fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Asset -.-> Job
    Config -.-> Job
    Graph -.-> Job

    Job(Job)

    Job -.-> Schedule
    Job -.-> Sensor
    Job ==> Definitions
```

## fresh-43-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-43-dagster, by our engine after mending](out/fresh-after/fresh-43-dagster.png)

**The library, merman**

![fresh-43-dagster, by merman](out/fresh-merman/fresh-43-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Type fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Op(Op)

    style Graph fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Type -.-> Op
    Op ==> Graph
```

## fresh-44-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-44-dagster, by our engine after mending](out/fresh-after/fresh-44-dagster.png)

**The library, merman**

![fresh-44-dagster, by merman](out/fresh-merman/fresh-44-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    Partition(Partition)

    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Partition -.-> Asset
```

## fresh-45-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-45-dagster, by our engine after mending](out/fresh-after/fresh-45-dagster.png)

**The library, merman**

![fresh-45-dagster, by merman](out/fresh-merman/fresh-45-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    Resource(Resource)

    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Schedule fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Sensor fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Resource -.-> Asset
    Resource -.-> Schedule
    Resource -.-> Sensor
    Resource ==> Definitions
```

## fresh-46-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-46-dagster, by our engine after mending](out/fresh-after/fresh-46-dagster.png)

**The library, merman**

![fresh-46-dagster, by merman](out/fresh-merman/fresh-46-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    Type(Type)

    style Op fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Type -.-> Op
```

## fresh-47-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-47-dagster, by our engine after mending](out/fresh-after/fresh-47-dagster.png)

**The library, merman**

![fresh-47-dagster, by merman](out/fresh-merman/fresh-47-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Config fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Schedule(Schedule)

    Asset -.-> Schedule
    Config -.-> Schedule
    Job -.-> Schedule
    Schedule ==> Definitions
```

## fresh-48-dagster

**Ours**, after mending. The first time ours did not draw this: settings above it, `%%{init}%%`.

![fresh-48-dagster, by our engine after mending](out/fresh-after/fresh-48-dagster.png)

**The library, merman**

![fresh-48-dagster, by merman](out/fresh-merman/fresh-48-dagster.png)

**The source**

```text
%%{
  init: {
    'theme': 'base',
    'themeVariables': {
      'primaryColor': '#4F43DD',
      'primaryTextColor': '#FFFFFF',
      'primaryBorderColor': '#231F1B',
      'lineColor': '#DEDDFF',
      'secondaryColor': '#BDBAB7',
      'tertiaryColor': '#FFFFFF'
    }
  }
}%%
  graph LR
    style Asset fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Config fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Definitions fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px
    style Job fill:#BDBAB7,stroke:#BDBAB7,stroke-width:2px

    Sensor(Sensor)

    Asset -.-> Sensor
    Config -.-> Sensor
    Job -.-> Sensor
    Sensor ==> Definitions
```

## fresh-49-airflow

**Ours**

![fresh-49-airflow, by our engine](out/fresh/fresh-49-airflow.png)

**The library, merman**

![fresh-49-airflow, by merman](out/fresh-merman/fresh-49-airflow.png)

**The source**

```text
sequenceDiagram
    participant S as Scheduler
    participant API as Execution API
    participant Sup as Supervisor
    participant Side as Python sidecar
    participant RT as Lang SDK runtime

    Note over S,RT: Upstream task
    Sup->>API: ti_run
    API-->>Sup: TIRunContext with needs_mapped_length
    Sup->>RT: start task
    RT->>Sup: return value
    Sup->>Sup: measure map length
    Sup->>API: push XCom and map length
    S->>S: expand the mapped task into N task instances

    Note over S,RT: Mapped task instance i
    Sup->>API: ti_run
    API-->>Sup: arg_bindings as stored, no arithmetic
    Sup->>RT: start task
    RT->>Sup: ResolveArgBindings with its serialized Dag
    Sup->>Side: ResolveTaskArgs
    Side->>Side: rebuild the task with placeholder upstreams
    Side->>API: get upstream XComs (through Supervisor)
    API-->>Side: stored rows
    Side->>Side: deserialize through the XCom backend
    Side->>Side: resolve the expand input at index i, leave the outermost .map() off
    Side-->>Sup: literal and sequence bindings
    Sup-->>RT: literal and sequence bindings
    opt .map() callable
        RT->>RT: apply its own callable
    end
    RT->>Sup: return value
```

## fresh-50-airflow

**Ours**

![fresh-50-airflow, by our engine](out/fresh/fresh-50-airflow.png)

**The library, merman**

![fresh-50-airflow, by merman](out/fresh-merman/fresh-50-airflow.png)

**The source**

```text
flowchart TD
    A[Task code throws] --> B{SDK fail-fast error?}
    B -- yes --> F0[TaskState failed]
    B -- no --> C{Policy?}
    C -- none --> STD
    C -- SDK policy --> N[Evaluate in the runtime on the thrown error]
    C -- Python reference --> P[EvaluateRetryPolicy to the supervisor, which asks the sidecar]
    N -- throws --> STD
    P -- error or timeout --> STD
    N --> D{action}
    P --> D
    D -- fail --> F1[TaskState failed, retry_reason]
    D -- retry --> R{should_retry?}
    R -- yes --> RT[RetryTask, retry_delay_seconds, retry_reason]
    R -- no --> F1
    D -- reschedule --> RS{Within max_reschedules and reschedule_timeout?}
    RS -- yes --> RST[RescheduleTask at now + delay]
    RS -- no --> STD2[Standard logic, retry_reason names the bound]
    RS -- start date lookup fails --> STD
    D -- default --> STD
    STD[Standard logic] --> R2{should_retry?}
    R2 -- yes --> RT2[RetryTask]
    R2 -- no --> F2[TaskState failed]
```

## fresh-51-airflow

**Ours**

![fresh-51-airflow, by our engine](out/fresh/fresh-51-airflow.png)

**The library, merman**

![fresh-51-airflow, by merman](out/fresh-merman/fresh-51-airflow.png)

**The source**

```text
sequenceDiagram
    participant RT as Runtime
    participant SV as Supervisor
    participant HP as Python sidecar
    RT->>RT: task throws UpstreamError
    RT->>RT: RetryRules: no rule matches, default
    RT->>SV: EvaluateRetryPolicy(error, ref=LLMRetryPolicy, kwargs)
    SV->>HP: SidecarEvaluateRetryPolicy(masked error, ref, max_tries, ti, dag_run)
    HP->>HP: build the policy once per run, evaluate on LangSdkTaskError
    HP-->>SV: RetryDecisionResult(fail, "schema mismatch, not transient")
    SV-->>RT: RetryDecisionResult, with the reason masked
    RT->>SV: TaskState(failed, retry_reason="LLMRetryPolicy: schema mismatch, not transient (after RetryRules: no decision)")
```

## fresh-52-airflow

**Ours**

![fresh-52-airflow, by our engine](out/fresh/fresh-52-airflow.png)

**The library, merman**

![fresh-52-airflow, by merman](out/fresh-merman/fresh-52-airflow.png)

**The source**

```text
flowchart TD
    DAG["Dag queue and executor"] -->|copied when the task sets none| TASK["task queue and executor"]
    TASK --> TI["task instance queue and executor"]
    DAG -->|default| CBQ["callback_queue and callback_executor"]
    SET["callbackQueue and callbackExecutor"] -->|override| CBQ
    TI -->|started task| TYPE["callback type routing"]
    CBQ -->|Dag callback, never-started task| TYPE
    CBQ -->|sync deadline SDK function| DL["deadline routing"]
    OWN["own queue and executor of a Python reference or a deadline callback"] -->|first| ROW
    TYPE -->|resolved when the scheduler routes the request| ROW["callback row: queue and executor data keys"]
    DL --> ROW
    ROW --> EX["executor"]
    TEAM["team default executor and its default queue"] -->|when a key is unset| EX
```

## fresh-53-airflow

**Ours**

Ours does not draw this: it is a gantt diagram, a kind it does not read.

**The library, merman**

![fresh-53-airflow, by merman](out/fresh-merman/fresh-53-airflow.png)

**The source**

```text
---
displayMode: compact
---
gantt
  title Airflow metrics for a DAG run
  dateFormat HH:mm
  axisFormat %H:%M
  tickInterval 1hour

  section Events
    %% Milestones are "point in time" events, but they still take a duration.
    %% Setting it to 2 minutes here, I don't think it has any importance.

    DAG Scheduled         : milestone, dag_sched,   12:00, 2min
    DAG Starts            : milestone, dag_start,   13:00, 2min
    First task Scheduled  : milestone, task1_sched, 14:00, 2min
    Task N Scheduled      : milestone, taskN_sched, 15:00, 2min
    Task N starts running : milestone, taskN_start, 16:00, 2min
    Task N done           : milestone, taskN_done,  17:00, 2min
    Last task ends, DAG execution ends : milestone, end, 18:00, 2min

  section Metrics
    %% The start of the metrics can be conveniently marked with `after`,
    %% but with this kind of diagram, we have no way to "bind" the end to a milestone,
    %% so the durations have to be computed manually, sorry.
    %%
    %% If you modify the events above, make sure with your eyes that those metrics still match what they're supposed to.

    dagrun.schedule_delay           : after dag_sched, 1h
    first_task_scheduling_delay     : after dag_sched, 2h
    duration.success/failure.dag_id : after dag_start, 5h
    task_id.duration                : after taskN_start, 1h
    task N landing time (only in airflow UI) : after dag_sched, 5h
```

## fresh-54-electron

**Ours**

Ours does not draw this: it is a gantt diagram, a kind it does not read.

**The library, merman**

![fresh-54-electron, by merman](out/fresh-merman/fresh-54-electron.png)

**The source**

```text
gantt
    title Electron release cycle
    dateFormat  YYYY-MM-DD
    axisFormat  Week %W
    todayMarker off
    section v41
    Alpha phase                    :a1, 2026-01-19, 4w
    M146 enters Chrome beta        :milestone, bm1, after a1, 0d
    Beta phase                     :b1, after a1, 4w
    M146 enters Chrome stable      :milestone, s1, after b1, 0d
    Supported until v44 release    :active, after b1, 12w
    section v42
    Alpha phase                    :a2, after b1, 4w
    M148 enters Chrome beta        :milestone, bm2, after a2, 0d
    Beta phase                     :b2, after a2, 4w
    M148 enters Chrome stable      :milestone, s2, after b2, 0d
    Supported until v45 release    :active, after b2, 4w
```

## fresh-55-electron

**Ours**

Ours does not draw this: it is a gitGraph diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has git graphs switched off.

**The source**

```text
gitGraph
    commit
    commit
    branch N-x-y
    checkout main
    commit id:"fix-1"
    checkout N-x-y
    cherry-pick id:"fix-1"
    checkout main
    commit id:"fix-2"
    checkout N-x-y
    cherry-pick id:"fix-2"
    checkout main
    commit
    commit
```

## fresh-56-electron

**Ours**

Ours does not draw this: it is a gitGraph diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has git graphs switched off.

**The source**

```text
gitGraph
    commit
    branch "41-x-y"
    checkout main
    commit
    commit
    commit id:"fix-a"
    checkout "41-x-y"
    cherry-pick id:"fix-a"
    checkout main
    commit
    commit id:"fix-b"
    checkout "41-x-y"
    cherry-pick id:"fix-b"
    checkout main
    commit
    branch "42-x-y"
    checkout main
    commit
    commit id:"fix-c"
    checkout "41-x-y"
    cherry-pick id:"fix-c"
    checkout "42-x-y"
    cherry-pick id:"fix-c"
    checkout main
    commit
    commit id:"fix-d"
    checkout "41-x-y"
    cherry-pick id:"fix-d"
    checkout "42-x-y"
    cherry-pick id:"fix-d"
    checkout main
    commit
```

## fresh-57-electron

**Ours**

Ours does not draw this: it is a gantt diagram, a kind it does not read.

**The library, merman**

![fresh-57-electron, by merman](out/fresh-merman/fresh-57-electron.png)

**The source**

```text
gantt
    title Electron release cycle
    dateFormat  YYYY-MM-DD
    axisFormat  Week %W
    todayMarker off
    section v41
    Alpha phase                    :a1, 2026-01-19, 4w
    M146 enters Chrome beta        :milestone, bm1, after a1, 0d
    Beta phase                     :b1, after a1, 4w
    M146 enters Chrome stable      :milestone, s1, after b1, 0d
    Supported until v44 release    :active, after b1, 12w
    section v42
    Alpha phase                    :a2, after b1, 4w
    M148 enters Chrome beta        :milestone, bm2, after a2, 0d
    Beta phase                     :b2, after a2, 4w
    M148 enters Chrome stable      :milestone, s2, after b2, 0d
    Supported until v45 release    :active, after b2, 4w
```

## fresh-58-electron

**Ours**

Ours does not draw this: it is a gitGraph diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has git graphs switched off.

**The source**

```text
gitGraph
    commit
    commit
    commit
    branch "42-x-y"
    checkout "42-x-y"
    commit tag:"v42.0.0-alpha.1"
```

## fresh-59-electron

**Ours**

Ours does not draw this: it is a gitGraph diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has git graphs switched off.

**The source**

```text
gitGraph
    commit
    commit
    commit
    branch "42-x-y"
    checkout "42-x-y"
    commit id:"42.0.0-alpha.1" tag:"v42.0.0-alpha.1"
    checkout "main"
    commit
    commit id:"fix-1"
    checkout "42-x-y"
    cherry-pick id:"fix-1" tag:"v42.0.0-alpha.2"
```

## fresh-60-electron

**Ours**

Ours does not draw this: it is a gitGraph diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has git graphs switched off.

**The source**

```text
gitGraph
    commit
    commit
    commit
    branch "42-x-y"
    checkout "42-x-y"
    commit id:"42.0.0-alpha.1" tag:"v42.0.0-alpha.1"
    checkout "main"
    commit
    commit id:"fix-1"
    checkout "42-x-y"
    cherry-pick id:"fix-1" tag:"v42.0.0-alpha.2"
    checkout "main"
    commit
    commit
    commit id:"fix-2"
    checkout "42-x-y"
    cherry-pick id:"fix-2" tag:"v42.0.0-beta.1"
```

## fresh-61-electron

**Ours**

Ours does not draw this: it is a gitGraph diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has git graphs switched off.

**The source**

```text
gitGraph
    commit
    commit
    commit
    branch "42-x-y"
    checkout "42-x-y"
    commit id:"42.0.0-alpha.1" tag:"v42.0.0-alpha.1"
    checkout "main"
    commit
    commit id:"fix-1"
    checkout "42-x-y"
    cherry-pick id:"fix-1" tag:"v42.0.0-alpha.2"
    checkout "main"
    commit
    commit
    commit id:"fix-2"
    checkout "42-x-y"
    cherry-pick id:"fix-2" tag:"v42.0.0-beta.1"
    checkout "main"
    commit id:"fix-3"
    checkout "42-x-y"
    cherry-pick id:"fix-3" tag:"v42.0.0"
    checkout "main"
    branch "43-x-y"
    checkout "43-x-y"
    commit id:"43.0.0-alpha.1" tag:"v43.0.0-alpha.1"
    checkout "main"
    commit id:"security-fix"
    checkout "42-x-y"
    cherry-pick id:"security-fix" tag:"v42.0.1"
    checkout "43-x-y"
    cherry-pick id:"security-fix" tag:"v43.0.0-alpha.2"
```

## fresh-62-electron

**Ours**

Ours does not draw this: it is a gitGraph diagram, a kind it does not read.

**The library, merman**

The library does not draw this: the trial has git graphs switched off.

**The source**

```text
---
config:
  gitGraph:
    mainBranchName: 'master'
---
gitGraph
    commit
    branch "bugfix-1"
    checkout "bugfix-1"
    commit
    checkout master
    merge "bugfix-1" tag:"1.8.1"
    branch "feature"
    checkout "feature"
    commit
    checkout master
    merge "feature" tag:"1.8.2"
    branch "bugfix-2"
    checkout "bugfix-2"
    commit
    checkout master
    merge "bugfix-2" tag:"1.8.3"
```

## fresh-63-openai-agents-python

**Ours**, after mending. The first time ours did not draw this: `<small>`.

![fresh-63-openai-agents-python, by our engine after mending](out/fresh-after/fresh-63-openai-agents-python.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-literal-label`.

**The source**

```text
flowchart LR
    agent["SandboxAgent<br/><small>full Agent + sandbox defaults</small>"]
    config["SandboxRunConfig<br/><small>client / session / resume inputs</small>"]
    runner["Runner<br/><small>prepare instructions<br/>bind capability tools</small>"]
    sandbox["sandbox session<br/><small>workspace where commands run<br/>and files change</small>"]
    saved["saved state / snapshot<br/><small>for resume or fresh-start later</small>"]

    agent --> runner
    config --> runner
    runner --> sandbox
    sandbox --> saved
```

## fresh-64-openai-agents-python

**Ours**

![fresh-64-openai-agents-python, by our engine](out/fresh/fresh-64-openai-agents-python.png)

**The library, merman**

![fresh-64-openai-agents-python, by merman](out/fresh-merman/fresh-64-openai-agents-python.png)

**The source**

```text
sequenceDiagram
    participant App
    participant Runner
    participant Client
    participant Sandbox

    App->>Runner: Runner.run(..., SandboxRunConfig(client=...))
    Runner->>Client: create or resume sandbox
    Client-->>Runner: sandbox session
    Runner->>Sandbox: start, run tools
    Runner->>Sandbox: stop and persist snapshot
    Runner->>Client: delete runner-owned resources

    App->>Client: create(...)
    Client-->>App: sandbox session
    App->>Sandbox: async with sandbox
    App->>Runner: Runner.run(..., SandboxRunConfig(session=sandbox))
    Runner->>Sandbox: run tools
    App->>Sandbox: cleanup on context exit / aclose()
```

## fresh-65-openai-agents-python

**Ours**, after mending. The first time ours did not draw this: `a:::class`.

![fresh-65-openai-agents-python, by our engine after mending](out/fresh-after/fresh-65-openai-agents-python.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-node-style`.

**The source**

```text
graph LR
    %% Input
    A["🎤 Audio Input"]

    %% Voice Pipeline
    subgraph Voice_Pipeline [Voice Pipeline]
        direction TB
        B["Transcribe (speech-to-text)"]
        C["Your Code"]:::highlight
        D["Text-to-speech"]
        B --> C --> D
    end

    %% Output
    E["🎧 Audio Output"]

    %% Flow
    A --> Voice_Pipeline
    Voice_Pipeline --> E

    %% Custom styling
    classDef highlight fill:#ffcc66,stroke:#333,stroke-width:1px,font-weight:700;
```

## fresh-66-openai-agents-python

**Ours**, after mending. The first time ours did not draw this: `a:::class`.

![fresh-66-openai-agents-python, by our engine after mending](out/fresh-after/fresh-66-openai-agents-python.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-node-style`.

**The source**

```text
graph LR
    %% Input
    A["🎤 Audio Input"]

    %% Voice Pipeline
    subgraph Voice_Pipeline [Voice Pipeline]
        direction TB
        B["Transcribe (speech-to-text)"]
        C["Your Code"]:::highlight
        D["Text-to-speech"]
        B --> C --> D
    end

    %% Output
    E["🎧 Audio Output"]

    %% Flow
    A --> Voice_Pipeline
    Voice_Pipeline --> E

    %% Custom styling
    classDef highlight fill:#ffcc66,stroke:#333,stroke-width:1px,font-weight:700;
```

## fresh-67-openai-agents-python

**Ours**, after mending. The first time ours did not draw this: `<small>`.

![fresh-67-openai-agents-python, by our engine after mending](out/fresh-after/fresh-67-openai-agents-python.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-literal-label`.

**The source**

```text
flowchart LR
    agent["SandboxAgent<br/><small>full Agent + sandbox defaults</small>"]
    config["SandboxRunConfig<br/><small>client / session / resume inputs</small>"]
    runner["Runner<br/><small>prepare instructions<br/>bind capability tools</small>"]
    sandbox["sandbox session<br/><small>workspace where commands run<br/>and files change</small>"]
    saved["saved state / snapshot<br/><small>for resume or fresh-start later</small>"]

    agent --> runner
    config --> runner
    runner --> sandbox
    sandbox --> saved
```

## fresh-68-openai-agents-python

**Ours**

![fresh-68-openai-agents-python, by our engine](out/fresh/fresh-68-openai-agents-python.png)

**The library, merman**

![fresh-68-openai-agents-python, by merman](out/fresh-merman/fresh-68-openai-agents-python.png)

**The source**

```text
sequenceDiagram
    participant App
    participant Runner
    participant Client
    participant Sandbox

    App->>Runner: Runner.run(..., SandboxRunConfig(client=...))
    Runner->>Client: create or resume sandbox
    Client-->>Runner: sandbox session
    Runner->>Sandbox: start, run tools
    Runner->>Sandbox: stop and persist snapshot
    Runner->>Client: delete runner-owned resources

    App->>Client: create(...)
    Client-->>App: sandbox session
    App->>Sandbox: async with sandbox
    App->>Runner: Runner.run(..., SandboxRunConfig(session=sandbox))
    Runner->>Sandbox: run tools
    App->>Sandbox: cleanup on context exit / aclose()
```

## fresh-69-cilium

**Ours**

![fresh-69-cilium, by our engine](out/fresh/fresh-69-cilium.png)

**The library, merman**

![fresh-69-cilium, by merman](out/fresh-merman/fresh-69-cilium.png)

**The source**

```text
sequenceDiagram
	participant K as Kubernetes
	participant C as Controller
	participant I as SharedInformers
	participant M as BGPRouterManager

	K ->> C: CiliumBGPClusterConfig event
	C ->> I: Query shared informers for current cached state
	C ->> C: Evaluate if any reconciliation is necessary
	alt reconciliation is necessary
		C ->> M: Call down to BGPRouterManager
		M ->> M: Reconcile configured BGP servers
	else reconciliation is not necessary
		C ->> C: Sleep until next event
	end
```

## fresh-70-cilium

**Ours**, after mending. The first time ours did not draw this: a `:` in the name of a box.

![fresh-70-cilium, by our engine after mending](out/fresh-after/fresh-70-cilium.png)

**The library, merman**

![fresh-70-cilium, by merman](out/fresh-merman/fresh-70-cilium.png)

**The source**

```text
flowchart 
    subgraph agent
        agent:node_spec("node event")
        agent:node_config_spec("CiliumBGPNodeConfig event")
        agent:signal("control loop")
    end
    agent:node_spec---agent:signal
    agent:node_config_spec---agent:signal

    subgraph manager
        manager:router_manager("router manager")
        manager:reconcilers("reconcilers")
        manager:servers("server configs")
    end
    agent:signal---manager:router_manager
    manager:router_manager-->manager:servers
    manager:router_manager-->manager:reconcilers

    subgraph types
        types:bgp("cilium bgp")
        types:router("bgp interface")
    end

    subgraph gobgp
    gobgp:gobgp("gobgp client")
    end

    manager:reconcilers-->gobgp:gobgp
```

## fresh-71-cilium

**Ours**, after mending. The first time ours did not draw this: a label over more than one line.

![fresh-71-cilium, by our engine after mending](out/fresh-after/fresh-71-cilium.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-literal-label`.

**The source**

```text
flowchart TD
    subgraph Remote Cluster
        remoteService["`
            Service
            metadata:
                name: my-svc
                namespace: my-ns
            spec: (...)
        `"]
        remoteServiceExport["`
            ServiceExport
            metadata:
                name: my-svc
                namespace: my-ns
        `"]
        clustermeshAPIServer["ClusterMesh API Server"]

        remoteService --> remoteServiceExport
        remoteServiceExport --> clustermeshAPIServer
    end
    subgraph Local Cluster
        serviceImport["`
        ServiceImport
        metadata:
            name: my-svc
            namespace: my-ns
        spec:
            - IPs
            - Ports
            - Type (Headless or ClusterIP)
            - Session affinity fields
        `"]
        derivedService["`
        Service (derived)
        metadata:
            name: derived-$hash
            namespace: my-ns
            OwnerReference: ServiceImport (my-svc)
            annotations:
                service.cilium.io/global: true
        spec: (inherited from ServiceImport)
        `"]

        serviceImport -->|mcsAPIServiceReconciler| derivedService

        localService["`
        Service
        metadata:
            name: my-svc
            namespace: my-ns
        spec: (...)
        `"]
        localServiceExport["`
            ServiceExport
            metadata:
                name: my-svc
                namespace: my-ns
        `"]

        clustermeshAPIServer --> kvstoremesh
        localService --> localServiceExport
        localServiceExport & kvstoremesh --> |mcsAPIServiceImportReconciler| serviceImport

        bpfMaps["BPF Maps"]
        remoteEndpointslices["Remote EndpointSlices"]
        localEndpointslices["Local EndpointSlices"]
        derivedService --> |BPF maps via the global annotations| bpfMaps
        derivedService --> |endointslicesync via an optional annotation or if the service is Headless| remoteEndpointslices
        derivedService --> |mcsAPIEndpointSliceMirrorReconciler| localEndpointslices
    end
```

## fresh-72-cilium

**Ours**

![fresh-72-cilium, by our engine](out/fresh/fresh-72-cilium.png)

**The library, merman**

![fresh-72-cilium, by merman](out/fresh-merman/fresh-72-cilium.png)

**The source**

```text
flowchart TD
    cache["cacheImpl<br/>Cache lock and shared generation source"]
    node["nodeState<br/>Persistent supported node and epoch<br/>Desired and published generation boundaries"]
    desired["resourceMaps<br/>Desired entries by TypeURL and name"]
    entry["resourceEntry<br/>Immutable resource or removal tombstone<br/>Revision and originating TransactionID"]
    types["resourceTypeState<br/>Changed names, aggregate and corrective generations<br/>Epoch negotiation and rollback ownership"]
    snapshot["ciliumSnapshot<br/>Latest installed immutable protocol view"]
    group["snapshotResourceGroup<br/>Immutable resources and aggregate generation<br/>Aggregate wire version and Delta per-resource versions"]
    protobuf["Immutable protobufs<br/>Shared between desired and published views"]
    pending["pendingPublication<br/>Latest unpublished boundary and affected types<br/>Sparse rollback state awaiting publication"]

    cache -->|nodeStates: fixed set| node
    cache -->|embedded go-control-plane cache| snapshot
    node -->|resources| desired
    desired -->|name entries| entry
    node -->|typeStates: Slots| types
    node -->|pendingPublication: optional| pending
    snapshot -->|Slots indexed by TypeURL| group
    entry -.->|resource| protobuf
    group -.->|resource values| protobuf
```

## fresh-73-cilium

**Ours**

![fresh-73-cilium, by our engine](out/fresh/fresh-73-cilium.png)

**The library, merman**

![fresh-73-cilium, by merman](out/fresh-merman/fresh-73-cilium.png)

**The source**

```text
flowchart TD
    cache["cacheImpl<br/>Channel-owned relay index"]
    node["nodeState<br/>Persistent known node"]
    watches["nodeWatchState<br/>Open watch sets indexed by TypeURL"]
    watch["trackedWatch<br/>One outstanding subscription<br/>Request names and cancellation"]
    relay["watchRelay<br/>Open watches sharing a response channel"]
    inner["inner channel<br/>Buffers go-control-plane responses under locks"]
    outer["outer channel<br/>Delivers responses to the stream after unlocking"]

    cache -->|watchRelays: channel to relay| relay
    node -->|openWatches| watches
    watches -.->|sets of watch pointers| watch
    relay -.->|watches: pointer set| watch
    watch -.->|state| node
    watch -.->|relay| relay
    relay --> inner
    relay --> outer
    inner -.->|collected and forwarded after unlocking| outer
```

## fresh-74-cilium

**Ours**

![fresh-74-cilium, by our engine](out/fresh/fresh-74-cilium.png)

**The library, merman**

![fresh-74-cilium, by merman](out/fresh-merman/fresh-74-cilium.png)

**The source**

```text
flowchart TD
    callbacks["CompletionCallbacks<br/>Caller waits, acceptance evidence, response identities"]
    node["callbackNodeState<br/>Current publication reference and per-TypeURL state"]
    types["typeURLState<br/>Pending generations, accepted resources, latest response"]
    accepted["acceptedResourceGroup<br/>ACKed immutable group and sparse per-name overrides"]
    override["acceptedResource<br/>Resource and accepting response boundary"]
    latest["responseState<br/>Latest response summary and accepted/rejected versions"]
    generation["pendingGeneration<br/>Response association and required names<br/>Response-owned rollback, independent of caller waits"]
    stream["callbackStreamState<br/>Node identity and per-TypeURL response slots<br/>Metadata for the encoded Delta response"]
    response["pendingResponse<br/>Exact nonce, version, and generation boundary"]
    coverage["responseCoverage<br/>Immutable group reference<br/>Requested and returned names"]
    wait["resourceWait<br/>One caller's ACK requirements and wait cleanup"]
    scope["ResourceScope<br/>Required names and revisions"]
    rollback["rollbackLifecycle<br/>Cache-owned response recovery"]

    callbacks -->|nodes: node ID map| node
    node -->|typeURLs: Slots| types
    types -->|acceptedResources| accepted
    accepted -->|partial: name map| override
    types -->|response| latest
    latest -->|embedded latest summary| response
    types -->|pendingGenerations: entries and generation boundaries| generation
    generation -.->|rollback| rollback
    generation -->|scope, once a response is collected| scope
    callbacks -->|streams: mode and stream ID map| stream
    stream -->|responses: independent Slots| response
    response -->|coverage| coverage
    callbacks -->|pendingWaits: completion pointer map| wait
    wait -->|scope| scope
```

## fresh-75-cilium

**Ours**

![fresh-75-cilium, by our engine](out/fresh/fresh-75-cilium.png)

**The library, merman**

![fresh-75-cilium, by merman](out/fresh-merman/fresh-75-cilium.png)

**The source**

```text
flowchart TD
    node["nodeState<br/>Persistent desired-state owner"]
    state["rollbackState<br/>Live caller and response lifecycle sets"]
    caller["rollbackLifecycle: caller-owned<br/>Terminal Revert or Finalize<br/>Usable after an Envoy ACK"]
    response["rollbackLifecycle: response-owned<br/>Survives caller timeout or finalization<br/>Claimed by a response<br/>Retained after recovery failure"]
    inverse["resources<br/>Caller rollback state"]
    singleton["singletonResource<br/>One TypeURL, name, and previous resourceEntry"]
    maps["resourceMaps<br/>Larger caller rollback state by TypeURL and name"]
    resources["rollbackResources<br/>Response recovery by name for one TypeURL"]
    entry["rollbackEntry<br/>Previous resourceEntry and expected TransactionID"]
    types["resourceRollbackState<br/>Per-TypeURL unsent lifecycle reference<br/>Removal-owner counts by name and transaction"]
    pending["pendingPublication<br/>Sparse per-TypeURL rollback state<br/>Not yet transferred to a response lifecycle"]

    node -->|pendingPublication: optional| pending
    pending -->|rollbacks: Map| resources
    node -->|rollbacks| state
    state -->|callers| caller
    state -->|responses| response
    caller -.->|persistent state reference| node
    response -.->|persistent state reference| node
    caller -->|inverse| inverse
    inverse -->|singleton| singleton
    inverse -->|entries| maps
    response -->|resources| resources
    resources -->|name entries| entry
    node -->|typeStates slot: rollbacks| types
    types -.->|unsent| response
```

## fresh-76-docs

**Ours**

![fresh-76-docs, by our engine](out/fresh/fresh-76-docs.png)

**The library, merman**

![fresh-76-docs, by merman](out/fresh-merman/fresh-76-docs.png)

**The source**

```text
flowchart LR
    Dev["Your program"] --> Engine["Pulumi engine"]
    Engine --> Cloud["Cloud provider"]
```

## fresh-77-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-77-docs, by our engine after mending](out/fresh-after/fresh-77-docs.png)

**The library, merman**

![fresh-77-docs, by merman](out/fresh-merman/fresh-77-docs.png)

**The source**

```text
flowchart LR
  A1(["`Push to master`"])
  A2(["`PR opened or pushed`"])
  A3(["`PR comment or review`"])
  A4(["`Cron schedule`"])
  A5(["`Upstream repo releases`"])
  F1["`Ship (8)`"]
  F2["`PR checks and preview (10)`"]
  F3["`AI review and merge gate (11)`"]
  F4["`Content upkeep (10)`"]
  F5["`Generated reference docs (22)`"]
  O1[("`www.pulumi.com`")]
  O2[("`www.pulumi-test.io`")]
  O3[("`PR preview bucket`")]
  O5[("`PR labels, cards, Sentinel check`")]
  O4[("`Bot-authored PRs`")]
  O7[("`S3 ledgers and indexes`")]
  A1 --> F1
  A2 --> F2
  A2 --> F3
  A3 --> F3
  A4 --> F1
  A4 --> F4
  A4 --> F5
  A5 --> F5
  F1 --> O1
  F1 --> O2
  F2 --> O3
  F2 --> O2
  F3 --> O5
  F4 --> O4
  F4 --> O7
  F5 --> O4
```

## fresh-78-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-78-docs, by our engine after mending](out/fresh-after/fresh-78-docs.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-literal-label`.

**The source**

```text
flowchart TD
  A["`Author opens PR`"] --> P["`pull-request.yml: unit tests, lint, build, preview bucket, Cypress`"]
  A --> X["`Path-filtered checks: example programs, review pipeline, support form, versioned docs`"]
  A --> DR{"`Draft?`"}
  DR -->|yes, until marked ready| WAIT["`No AI review yet`"]
  DR -->|no| T["`claude-triage.yml: labels, prose check, team request`"]
  WAIT -.->|ready_for_review| T
  T -->|workflow_run| R["`claude-code-review.yml: full review, cards pinned`"]
  A --> I{"`Touches infra paths?`"}
  I -->|yes| SD["`staging-deploy-auto.yml: deploy head to pulumi-test.io`"]
  SD --> SS["`staging-status.yml: commit status and Sentinel poke`"]
  R --> S["`review-sentinel.yml: the merge gate`"]
  SS --> S
  S --> H["`Approval from the routed team`"]
  H --> M["`Squash-merge to master`"]
  M --> BD["`build-and-deploy.yml to www.pulumi.com`"]
  M --> TD["`testing-build-and-deploy.yml to www.pulumi-test.io`"]
  M --> PC["`pr-closed.yml deletes preview buckets`"]
  BD -->|workflow_run, success| HC["`post-deployment-health-check.yml`"]
```

## fresh-79-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-79-docs, by our engine after mending](out/fresh-after/fresh-79-docs.png)

**The library, merman**

![fresh-79-docs, by merman](out/fresh-merman/fresh-79-docs.png)

**The source**

```text
flowchart TD
  EN["`make ensure: clean, deps, icon sprite, OpenAPI spec, theme assets`"] --> BS["`build-site.sh: meta images, Hugo production build, SDK version selectors, docs JSON, CSS purge`"]
  BS --> SY["`sync-and-test-bucket.sh update: new bucket for this run, s5cmd sync, Cypress smoke tests, metadata file`"]
  SY --> RD["`make-s3-redirects.sh: write 301 objects into the new bucket`"]
  RD --> SI["`generate-search-index.sh updates Algolia`"]
  SI --> AW["`await-in-progress.js waits for earlier runs, up to 45 minutes`"]
  AW --> RP["`run-pulumi.sh update on www-production`"]
  RP --> OR{"`check-publish-ordering.js: has a newer run already published?`"}
  OR -->|yes| STOP["`Refuse to publish`"]
  OR -->|no| UP["`pulumi up points CloudFront at the new bucket; the site is live`"]
```

## fresh-80-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-80-docs, by our engine after mending](out/fresh-after/fresh-80-docs.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-cluster-title-text`.

**The source**

```text
flowchart TD
  subgraph build["`build: no credentials`"]
    U["`make test-unit`"] --> C["`make ensure (scripts off), make lint`"]
    C --> B["`build-site.sh preview: baseURL is the bucket's S3 website`"]
    B --> SI["`scripts/search/main.js writes search-index.json`"]
  end
  subgraph deploy["`deploy: ESC and the testing AWS role`"]
    S["`sync-and-test-bucket.sh preview: bucket www-testing-pulumi-docs-origin-pr-N-sha, PR comment with the preview URL`"]
    S --> SU["`upload search-index.json`"]
    SU --> PV["`run-pulumi.sh preview: shows the infra diff, applies nothing`"]
    PV --> RD["`make-s3-redirects.sh`"]
  end
  subgraph test["`test: no credentials`"]
    CY["`Cypress against the preview`"] --> LH{"`layouts, theme, assets, static CSS/JS/images, or config changed?`"}
    LH -->|yes| L["`Lighthouse audit, report uploaded`"]
  end
  SI --> S
  RD --> CY
  L --> PC["`lighthouse-comment: posts the report as pulumi-bot`"]
```

## fresh-81-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-81-docs, by our engine after mending](out/fresh-after/fresh-81-docs.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-cluster-title-text`.

**The source**

```text
flowchart TD
  O["`PR opened non-draft, or ready_for_review`"] --> TR["`claude-triage.yml: domain labels, skip labels, Haiku and Vale prose check, request the routed team`"]
  TR -->|workflow_run| C1
  subgraph MAIN["`claude-code-review.yml`"]
    direction TB
    C1["`Resolve PR context: skip drafts, trivial PRs, most bot authors`"]
    C2["`Deterministic pre-steps: Vale, URL prefetch, frontmatter, Hugo build, added internal links`"]
    C3["`Claim extraction and verification, readthrough pass`"]
    C4["`Compose draft; the model edits it`"]
    C5["`Validate and normalize`"]
    C1 --> C2 --> C3 --> C4 --> C5
  end
  C5 --> PUB["`publish job, no model: evidence to S3, author card and reviewer brief`"]
  PUB --> SEN["`Re-evaluate the Sentinel`"]
  PUB --> RED["`redispatch job: if the head moved, review again`"]
```

## fresh-82-docs

**Ours**

![fresh-82-docs, by our engine](out/fresh/fresh-82-docs.png)

**The library, merman**

![fresh-82-docs, by merman](out/fresh-merman/fresh-82-docs.png)

**The source**

```text
stateDiagram-v2
  state "review:triaging" as tri
  state "review:in-progress" as inp
  state "review:no-blockers" as nb
  state "review:outstanding-issues" as oi
  state "review:error" as err
  state "review:stale" as st
  [*] --> tri: triage starts
  tri --> inp: main review starts
  inp --> nb: no blocking findings
  inp --> oi: blocking findings
  inp --> err: workflow failed
  nb --> st: push
  oi --> st: push
  st --> inp: update-review or auto-refresh
  err --> inp: new-review
```

## fresh-83-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-83-docs, by our engine after mending](out/fresh-after/fresh-83-docs.png)

**The library, merman**

![fresh-83-docs, by merman](out/fresh-merman/fresh-83-docs.png)

**The source**

```text
flowchart LR
  EV["`Push, label change, approval or dismissal, review lanes finishing, staging status`"] --> SE["`sentinel.py`"]
  SE --> R["`review: review ran at head`"]
  SE --> F["`findings: every finding answered`"]
  SE --> S["`staging: staging deploy at head (infra PRs)`"]
```

## fresh-84-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-84-docs, by our engine after mending](out/fresh-after/fresh-84-docs.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-cluster-title-text`.

**The source**

```text
flowchart TD
  LED[("`S3 content-review ledger`")] --> DISP["`review-existing-content.yml, weekdays: picks articles by importance and staleness`"]
  DISP -->|one dispatch per article| RV
  subgraph W["`content-review-article.yml`"]
    direction TB
    RV["`review job: model, no credentials, emits a patch`"] --> PB["`publish job: no model, holds credentials, runs publish-gate.py`"]
  end
  PB --> LED
  PB --> BPR["`Bot PR, then the normal review pipeline`"]
  BR["`blog-review-index.yml, weekdays`"] --> BIDX[("`S3 blog known-issues index (flag-only)`")]
  CL["`check-links.yml, daily`"] --> FBL["`Claude runs the fix-broken-links skill`"] --> LPR["`Bot PR`"]
```

## fresh-85-docs

**Ours**, after mending. The first time ours did not draw this: Markdown in a label.

![fresh-85-docs, by our engine after mending](out/fresh-after/fresh-85-docs.png)

**The library, merman**

The library does not draw this: its list of shapes does not hold `flowchart-literal-label`.

**The source**

```text
flowchart LR
  PP["`pulumi/pulumi release`"] -->|pulumi-cli| DISP["`pulumi-cli.yml dispatcher`"]
  DISP --> G1["`pulumi-cli-docs`"]
  DISP --> G2["`pulumi-sdk-typescript-docs`"]
  DISP --> G3["`pulumi-sdk-python-docs`"]
  DISP --> G4["`package-schema-docs`"]
  PD["`pulumi/pulumi dev build`"] -->|pulumi-cli-dev-version| G5["`pulumi-cli-dev-version`"]
  DN["`.NET SDK release`"] -->|pulumi-dotnet-sdk| G6["`pulumi-sdk-dotnet-docs and package-schema-docs-dotnet`"]
  JV["`Java SDK release`"] -->|pulumi-java-sdk| G7["`pulumi-sdk-java-docs and package-schema-docs-java`"]
  ES["`pulumi/esc release`"] -->|esc-cli| G8["`esc-cli`"]
  AG["`Workflow agent release`"] -->|customer-managed-workflow-agent| G9["`customer-managed-workflow-agent-cli`"]
```
