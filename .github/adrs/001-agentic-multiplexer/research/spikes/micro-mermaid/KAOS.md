# The 36 Mermaid diagrams of kaos, ours beside the library

**Our engine draws 36 of 36.** The library, merman, draws 27. I opened each of our pictures and compared it with its source. [The table](out/kaos/CHECK.md) says what I counted, what I mended and what is still not good.

**What is simplified**

- **Colours, blocks 3, 4, 6 to 10, 13, 15 and 16.** They were chosen for a white page, so they are turned for the dark one: pale grey is dim, a dark green line is a light green one. Dark boxes with white words stay as they are.
- **`direction LR` in a group, blocks 10 and 13.** Those groups run down. Mermaid ignores the line when an arrow goes into the group or out of it, and the library does the same. In block 11 the 2 boxes stand one under the other, as the line asks.
- Nothing else is left out, so no picture has a line under it that says so.

**What I judge weaker than GitHub's own drawing.** I did not have GitHub's pictures beside me. This is from the library, which places boxes as Mermaid does, and from how ours read.

- **Block 5** is the smallest, at 68%. On GitHub you can zoom.
- **Block 16** is at 70%, and its words are broken into short lines.
- **Block 13** is long, its groups stand in steps, and 2 arrows cross once.
- Blocks 27 and 20 are at 75% and 77%. Our boxes break words sooner than GitHub's, to stay large on a narrow page.

**Where the library has no picture**, it refuses bold and italic words in a label. That is 8 blocks. It refuses block 12 too, and why was not looked into.

## kaos-01-instructions

**Ours**

![kaos-01-instructions, by our engine](out/kaos/kaos-01-instructions.png)

**The library, merman**

![kaos-01-instructions, by merman](out/kaos-merman/kaos-01-instructions.png)

**The source**

```mermaid
graph LR
    A[Client] --> B[Agent]
    B --> C[Model API]
```

## kaos-02-readme

**Ours**

![kaos-02-readme, by our engine](out/kaos/kaos-02-readme.png)

**The library, merman**

![kaos-02-readme, by merman](out/kaos-merman/kaos-02-readme.png)

**The source**

```mermaid
flowchart TB
    subgraph operator["KAOS Operator"]
        ac["Agent Controller"]
        mc["MCPServer Controller"]
        mac["ModelAPI Controller"]
    end
    
    subgraph resources["Managed Resources"]
        agent["Agent Pod<br/>Agent Runtime"]
        mcp["MCP Server Pod<br/>MCP Tools"]
        model["ModelAPI Pod<br/>Ollama/LiteLLM"]
    end
    
    ac --> agent
    mc --> mcp
    mac --> model
    agent --> mcp
    agent --> model
```

## kaos-03-authorization

**Ours**

![kaos-03-authorization, by our engine](out/kaos/kaos-03-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart TB
  U["Users"]
  GW["Gateway Mesh"]
  UAuth["User Identity Service<br>(Keycloak, OIDC, etc)"]
  AAuth["Agent Identity Service<br>(ServiceAcct, OIDC, etc)"]
  Authz["KAOS Authz Service<br>(User+Agent Resource Access)"]
  TPE["Agent Impersonation Service<br>(Covered in Part 5)"]
  KAOS["KAOS Resources<br>(Agents, MCPs, Models)"]
  OP["⠀<br><b>KAOS Operator</b><br><br>(Syncs Identity<br> Tokens & Authorization<br> Graphs)<br>⠀"]

  subgraph req["Request path"]
    U --> GW
    GW --> KAOS
  end

  subgraph auth["Auth & Identity Providers"]
    UAuth ~~~ AAuth
    Authz ~~~ TPE
  end

  req <--> auth

  classDef part5 fill:#eeeeee,stroke:#bbbbbb,color:#999999,stroke-dasharray:4 3
  class TPE part5
```

## kaos-04-authorization

**Ours**

![kaos-04-authorization, by our engine](out/kaos/kaos-04-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart LR
  alice["alice<br/><i>group: researchers</i>"]
  bob["bob<br/><i>group: support</i>"]
  RES["researcher<br/><i>agent</i>"]
  NR["autobot<br/><i>autonomous agent</i>"]
  MCP["echo-mcp<br/><i>tool</i>"]
  MODEL["model-api<br/><i>model</i>"]

  alice -->|"(has access)"| RES
  bob -->|"(no access)"| RES
  RES -->|"(has access)"| MCP
  RES -->|"(has access)"| MODEL
  NR -->|"(has access)"| MODEL

  linkStyle 0 stroke:#2e7d32,stroke-width:2px
  linkStyle 1 stroke:#c62828,stroke-width:2px,stroke-dasharray:5 4
  linkStyle 2 stroke:#2e7d32,stroke-width:2px
  linkStyle 3 stroke:#2e7d32,stroke-width:2px
  linkStyle 4 stroke:#2e7d32,stroke-width:2px
```

## kaos-05-authorization

**Ours**

![kaos-05-authorization, by our engine](out/kaos/kaos-05-authorization.png)

**The library, merman**

![kaos-05-authorization, by merman](out/kaos-merman/kaos-05-authorization.png)

**The source**

```mermaid
flowchart LR
  REQ["Request<br/>+ signed token<br><br>(From User+Agent)"] --> GW["Gateway Mesh"]
  GW --> C1{"1. valid identity?<br><br> (For User+Agent)"}
  C1 -->|"no"| DENY["Denied"]
  C1 -->|"yes"| C2{"2. Authz Service <br>says allowed?"}
  C2 -->|"no / unreachable"| DENY
  C2 -->|"yes"| DEST["Agent · Tool · Model"]
```

## kaos-06-authorization

**Ours**

![kaos-06-authorization, by our engine](out/kaos/kaos-06-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart LR
  alice["alice<br/><i>group: researchers</i>"]
  bob["bob<br/><i>group: support</i>"]
  RES["researcher<br/><i>agent</i>"]
  NR["autobot<br/><i>autonomous agent</i>"]
  MCP["echo-mcp<br/><i>tool</i>"]
  MODEL["model-api<br/><i>model</i>"]

  alice -->|"AccessGrant"| RES
  bob -->|"(no grant)"| RES
  RES -->|"declared on the agent"| MCP
  RES -->|"declared on the agent"| MODEL
  NR -->|"declared on the agent"| MODEL

  linkStyle 0 stroke:#2e7d32,stroke-width:2px
  linkStyle 1 stroke:#c62828,stroke-width:2px,stroke-dasharray:5 4
  linkStyle 2 stroke:#2e7d32,stroke-width:2px
  linkStyle 3 stroke:#2e7d32,stroke-width:2px
  linkStyle 4 stroke:#2e7d32,stroke-width:2px
```

## kaos-07-authorization

**Ours**

![kaos-07-authorization, by our engine](out/kaos/kaos-07-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart LR
  alice["alice<br/><i>group: researchers</i>"]
  bob["bob<br/><i>group: support</i>"]
  RES["researcher<br/><i>agent</i>"]
  NR["autobot<br/><i>autonomous agent</i>"]
  MCP["echo-mcp<br/><i>tool</i>"]
  MODEL["model-api<br/><i>model</i>"]

  alice -->|"allow"| RES
  bob --> RES
  RES -->|"allow"| MCP
  RES -->|"allow"| MODEL
  NR --> MODEL

  classDef dim fill:#eeeeee,stroke:#bbbbbb,color:#999999
  class bob,NR dim
  linkStyle 0 stroke:#2e7d32,stroke-width:2px
  linkStyle 1 stroke:#dddddd,color:#bbbbbb
  linkStyle 2 stroke:#2e7d32,stroke-width:2px
  linkStyle 3 stroke:#2e7d32,stroke-width:2px
  linkStyle 4 stroke:#dddddd,color:#bbbbbb
```

## kaos-08-authorization

**Ours**

![kaos-08-authorization, by our engine](out/kaos/kaos-08-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart LR
  alice["alice<br/><i>group: researchers</i>"]
  bob["bob<br/><i>group: support</i>"]
  RES["researcher<br/><i>agent</i>"]
  NR["autobot<br/><i>autonomous agent</i>"]
  MCP["echo-mcp<br/><i>tool</i>"]
  MODEL["model-api<br/><i>model</i>"]

  alice --> RES
  bob -->|"deny"| RES
  RES --> MCP
  RES --> MODEL
  NR --> MODEL

  classDef dim fill:#eeeeee,stroke:#bbbbbb,color:#999999
  class alice,NR,MCP,MODEL dim
  linkStyle 0 stroke:#dddddd,color:#bbbbbb
  linkStyle 1 stroke:#c62828,stroke-width:2px,stroke-dasharray:5 4
  linkStyle 2 stroke:#dddddd,color:#bbbbbb
  linkStyle 3 stroke:#dddddd,color:#bbbbbb
  linkStyle 4 stroke:#dddddd,color:#bbbbbb
```

## kaos-09-authorization

**Ours**

![kaos-09-authorization, by our engine](out/kaos/kaos-09-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart LR
  alice["alice<br/><i>group: researchers</i>"]
  bob["bob<br/><i>group: support</i>"]
  RES["researcher<br/><i>agent</i>"]
  NR["autobot<br/><i>autonomous agent</i>"]
  MCP["echo-mcp<br/><i>tool</i>"]
  MODEL["model-api<br/><i>model</i>"]

  alice --> RES
  bob --> RES
  RES --> MCP
  RES --> MODEL
  NR -->|"allow (as itself)"| MODEL

  classDef dim fill:#eeeeee,stroke:#bbbbbb,color:#999999
  class alice,bob,RES,MCP dim
  linkStyle 0 stroke:#dddddd,color:#bbbbbb
  linkStyle 1 stroke:#dddddd,color:#bbbbbb
  linkStyle 2 stroke:#dddddd,color:#bbbbbb
  linkStyle 3 stroke:#dddddd,color:#bbbbbb
  linkStyle 4 stroke:#2e7d32,stroke-width:2px
```

## kaos-10-authorization

**Ours**

![kaos-10-authorization, by our engine](out/kaos/kaos-10-authorization.png)

**The library, merman**

![kaos-10-authorization, by merman](out/kaos-merman/kaos-10-authorization.png)

**The source**

```mermaid
flowchart TB
  subgraph idp["Identity providers"]
    direction LR
    UA["User Auth<br/>(Keycloak)"]
    AZ["KAOS Authz Service"]
    AA["Agent Auth<br/>(ServiceAccount / Keycloak)"]
  end
  subgraph req["Request path"]
    direction LR
    U["Users"]
    GW["Gateway Mesh"]
    RES["KAOS Resources<br/>(Agents, MCP, Models)"]
  end
  subgraph oob["Part 5 + out-of-band"]
    direction LR
    TP["3rd-Party Service<br/>(GitHub, ...)"]
    AIB["Agent Identity Broker<br/>(AIB)"]
    OP["KAOS Operator<br/>(auth sync)"]
  end

  UA <--> AZ
  AZ <--> AA
  U --> GW
  GW --> AZ
  GW --> RES
  OP -.->|"provisions users/groups at install"| UA
  OP -.->|"registers each agent as a client (DCR)"| AA
  OP -.->|"projects AccessGrant data"| AZ
  OP -.->|"keeps agent logical names current (Part 5)"| AIB

  classDef dim fill:#eeeeee,stroke:#bbbbbb,color:#999999
  classDef part5 fill:#eeeeee,stroke:#bbbbbb,color:#999999,stroke-dasharray:4 3
  class UA,AZ,AA,U,GW,RES dim
  class TP,AIB part5
  linkStyle 0 stroke:#dddddd
  linkStyle 1 stroke:#dddddd
  linkStyle 2 stroke:#dddddd
  linkStyle 3 stroke:#dddddd
  linkStyle 4 stroke:#dddddd
  linkStyle 8 stroke:#bbbbbb,color:#999999,stroke-dasharray:4 3
```

## kaos-11-authorization

**Ours**

![kaos-11-authorization, by our engine](out/kaos/kaos-11-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart LR
  subgraph realm["Keycloak realm: kaos"]
    direction TB
    G["groups<br/>researchers · support"]
    US["users<br/>alice · bob"]
  end
  US -->|"kaos auth login"| TOK["signed token<br/><i>sub=alice, groups=[researchers]</i>"]
  G -.->|"membership stamped<br/>as a claim"| TOK
  TOK -->|"sent with every request"| GWK["Gateway Mesh<br/>reads the groups claim"]
```

## kaos-12-authorization

**Ours**

![kaos-12-authorization, by our engine](out/kaos/kaos-12-authorization.png)

**The library, merman**, does not draw this block. Why was not looked into.

**The source**

```mermaid
flowchart LR
  P["alice / an agent"] -->|"request"| GW["Gateway Mesh"]
  GW -->|"who + what"| AZ["KAOS Authz Service"]
  AZ -->|"check rules"| GRANTS[("AccessGrants<br/>you declared")]
  AZ -->|"allow"| GW
  GW --> DEST["researcher / echo-mcp / model-api"]
  AZ -.->|"deny / unreachable"| STOP["denied"]
```

## kaos-13-authorization

**Ours**

![kaos-13-authorization, by our engine](out/kaos/kaos-13-authorization.png)

**The library, merman**

![kaos-13-authorization, by merman](out/kaos-merman/kaos-13-authorization.png)

**The source**

```mermaid
flowchart TB
  subgraph idp["Identity providers"]
    direction LR
    UA["User Auth<br/>(Keycloak)"]
    AZ["KAOS Authz Service"]
    AA["Agent Auth<br/>(ServiceAccount / Keycloak)"]
  end
  subgraph req["Request path"]
    direction LR
    U["Users"]
    GW["Gateway Mesh"]
    RES["KAOS Resources<br/>(Agents, MCP, Models)"]
  end
  subgraph oob["Part 5 + out-of-band"]
    direction LR
    TP["3rd-Party Service<br/>(GitHub, ...)"]
    AIB["Agent Identity Broker<br/>(AIB)"]
    OP["KAOS Operator<br/>(auth sync)"]
  end

  AA -->|"0. provides agent identity"| RES
  UA -->|"1. authenticates"| U
  U -->|"2. sends request"| GW
  GW -->|"4. verifies user + agent access"| AZ
  AZ -->|"5. verifies user"| UA
  AZ -->|"6. verifies agent"| AA
  GW -->|"7. third-party access"| AIB
  TP -->|"8. token granted"| AIB
  TP -->|"9. user consents"| U
  GW -->|"10. routes request"| RES

  classDef dim fill:#eeeeee,stroke:#bbbbbb,color:#999999
  class UA,AZ,AA,OP dim
  linkStyle 0 stroke:#dddddd,color:#bbbbbb
  linkStyle 1 stroke:#dddddd,color:#bbbbbb
  linkStyle 2 stroke:#dddddd,color:#bbbbbb
  linkStyle 3 stroke:#dddddd,color:#bbbbbb
  linkStyle 4 stroke:#dddddd,color:#bbbbbb
  linkStyle 5 stroke:#dddddd,color:#bbbbbb
```

## kaos-14-authorization

**Ours**

![kaos-14-authorization, by our engine](out/kaos/kaos-14-authorization.png)

**The library, merman**, does not draw this block: bold or italic words.

**The source**

```mermaid
flowchart TB
  S1["1. kaos agent invoke researcher --user alice<br/><i>refused: needs approval — no token on file</i>"]
  S2["2. kaos auth connect github --user alice<br/><i>alice consents on GitHub; the AIB stores her token</i>"]
  S3["3. retry the invoke<br/><i>allowed — acting as alice on github</i>"]
  S1 --> S2
  S2 --> S3
```

## kaos-15-autonomous-agent

**Ours**

![kaos-15-autonomous-agent, by our engine](out/kaos/kaos-15-autonomous-agent.png)

**The library, merman**

![kaos-15-autonomous-agent, by merman](out/kaos-merman/kaos-15-autonomous-agent.png)

**The source**

```mermaid
flowchart TD
    A[Pod Starts] --> B[Load Goal from CRD]
    B --> C[Iteration N: Send Goal to Agent]
    C --> D{Agent Reasons + Uses Tools}
    D --> E[Store Results in Memory]
    E --> F[Wait intervalSeconds]
    F --> C
    style A fill:#2d6a4f,color:#fff
    style C fill:#1a5276,color:#fff
    style D fill:#7d3c98,color:#fff
    style F fill:#b7950b,color:#fff
```

## kaos-16-autonomous-agent

**Ours**

![kaos-16-autonomous-agent, by our engine](out/kaos/kaos-16-autonomous-agent.png)

**The library, merman**

![kaos-16-autonomous-agent, by merman](out/kaos-merman/kaos-16-autonomous-agent.png)

**The source**

```mermaid
flowchart LR
    subgraph Kubernetes Cluster
        subgraph KAOS Resources
            MA[ModelAPI<br/>Ollama smollm2:135m]
            MCP1[MCP: kubernetes<br/>kubectl get pods, svcs]
            MCP2[MCP: python-string<br/>generate_health_report<br/>check_pod_status]
            AG[Agent: cluster-monitor<br/>autonomous loop ∞]
        end
        subgraph RBAC
            SA[ServiceAccount<br/>k8s-monitor-sa]
            R[Role: read-only<br/>pods, services, events]
        end
    end
    AG -->|model calls| MA
    AG -->|tool calls| MCP1
    AG -->|tool calls| MCP2
    MCP1 ---|uses| SA
    SA ---|bound to| R
    style AG fill:#2d6a4f,color:#fff
    style MA fill:#b7950b,color:#fff
    style MCP1 fill:#7d3c98,color:#fff
    style MCP2 fill:#7d3c98,color:#fff
```

## kaos-17-custom-agent

**Ours**

![kaos-17-custom-agent, by our engine](out/kaos/kaos-17-custom-agent.png)

**The library, merman**

![kaos-17-custom-agent, by merman](out/kaos-merman/kaos-17-custom-agent.png)

**The source**

```mermaid
sequenceDiagram
    participant User
    participant CustomAgent
    participant ModelAPI

    User->>CustomAgent: "Add 5 and 3"
    CustomAgent->>ModelAPI: Generate response
    ModelAPI-->>CustomAgent: Use add tool
    Note over CustomAgent: Executes custom add() tool
    CustomAgent->>ModelAPI: Continue with result
    ModelAPI-->>CustomAgent: Final response
    CustomAgent-->>User: "The result of 5 + 3 is 8."
```

## kaos-18-custom-mcp-server

**Ours**

![kaos-18-custom-mcp-server, by our engine](out/kaos/kaos-18-custom-mcp-server.png)

**The library, merman**

![kaos-18-custom-mcp-server, by merman](out/kaos-merman/kaos-18-custom-mcp-server.png)

**The source**

```mermaid
sequenceDiagram
    participant User
    participant Agent
    participant ModelAPI
    participant MCPServer
    
    User->>Agent: "What's the weather in Paris?"
    Agent->>ModelAPI: Generate response
    ModelAPI-->>Agent: Use get_weather tool
    Agent->>MCPServer: Call get_weather("Paris")
    MCPServer-->>Agent: "Weather in Paris: 22°C, sunny"
    Agent->>ModelAPI: Continue with tool result
    ModelAPI-->>Agent: Final response
    Agent-->>User: "The weather in Paris is 22°C and sunny."
```

## kaos-19-fastmcp-codemode

**Ours**

![kaos-19-fastmcp-codemode, by our engine](out/kaos/kaos-19-fastmcp-codemode.png)

**The library, merman**

![kaos-19-fastmcp-codemode, by merman](out/kaos-merman/kaos-19-fastmcp-codemode.png)

**The source**

```mermaid
graph LR
    A[User Request] --> B[Agent]
    B --> C[FastMCP CodeMode Gateway]
    C --> D[Calculator MCP]
    C --> E[Text Utils MCP]
```

## kaos-20-kaos-monkey

**Ours**

![kaos-20-kaos-monkey, by our engine](out/kaos/kaos-20-kaos-monkey.png)

**The library, merman**

![kaos-20-kaos-monkey, by merman](out/kaos-merman/kaos-20-kaos-monkey.png)

**The source**

```mermaid
graph LR
    A[User Request] --> B[KAOS Monkey Agent]
    B --> C[Mock LLM Response]
    C --> D{Tool Call?}
    D -->|Yes| E[Kubernetes MCP Server]
    E --> F[Kubernetes API]
    D -->|No| G[Final Response]
```

## kaos-21-memory

**Ours**

![kaos-21-memory, by our engine](out/kaos/kaos-21-memory.png)

**The library, merman**

![kaos-21-memory, by merman](out/kaos-merman/kaos-21-memory.png)

**The source**

```mermaid
graph LR
    U1[Session 1: user message] --> A[Agent]
    A -->|automatic flush| M[(MemoryStore)]
    U2[Session 2: new session] --> A
    A -->|separate window| M
    M --> R[Raw turns stay isolated ✓]
```

## kaos-22-multi-agent-telemetry

**Ours**

![kaos-22-multi-agent-telemetry, by our engine](out/kaos/kaos-22-multi-agent-telemetry.png)

**The library, merman**

![kaos-22-multi-agent-telemetry, by merman](out/kaos-merman/kaos-22-multi-agent-telemetry.png)

**The source**

```mermaid
graph TB
    User[User Request] --> C[Coordinator]
    C --> R[Researcher Agent]
    C --> A[Analyst Agent]
    R --> C
    A --> C
    C --> Response[Synthesized Response]
```

## kaos-23-unified-mcp-gateway

**Ours**

![kaos-23-unified-mcp-gateway, by our engine](out/kaos/kaos-23-unified-mcp-gateway.png)

**The library, merman**

![kaos-23-unified-mcp-gateway, by merman](out/kaos-merman/kaos-23-unified-mcp-gateway.png)

**The source**

```mermaid
graph LR
    A[User Request] --> B[Agent]
    B --> C[pctx Gateway]
    C --> D[Calculator MCP]
    C --> E[Text Utils MCP]
```

## kaos-24-concepts

**Ours**

![kaos-24-concepts, by our engine](out/kaos/kaos-24-concepts.png)

**The library, merman**

![kaos-24-concepts, by merman](out/kaos-merman/kaos-24-concepts.png)

**The source**

```mermaid
flowchart TB
    subgraph cluster["Kubernetes Cluster"]
        subgraph system["kaos-system namespace"]
            operator["Agentic Operator Controller<br/>• AgentReconciler<br/>• ModelAPIReconciler<br/>• MCPServerReconciler"]
        end
        
        subgraph user["User Namespace"]
            agent["Agent Pod"]
            modelapi["ModelAPI<br/>(LiteLLM)"]
            llm["LLM<br/>(Ollama)"]
            mcp["MCPServer<br/>(Tools)"]
            
            agent --> modelapi
            modelapi --> llm
            agent --> mcp
        end
    end
```

## kaos-25-gateway-api

**Ours**

![kaos-25-gateway-api, by our engine](out/kaos/kaos-25-gateway-api.png)

**The library, merman**

![kaos-25-gateway-api, by merman](out/kaos-merman/kaos-25-gateway-api.png)

**The source**

```mermaid
flowchart TB
    client["External Client<br/>http://gateway-host/{namespace}/{type}/{name}/..."]
    
    subgraph gateway["Gateway (envoy, nginx, etc.)"]
        route1["HTTPRoute<br/>/ns/agent/a"]
        route2["HTTPRoute<br/>/ns/modelapi/m"]
        route3["HTTPRoute<br/>/ns/mcp/m"]
    end
    
    subgraph user["User Namespace"]
        svc1["Agent Service"]
        svc2["ModelAPI Service"]
        svc3["MCPServer Service"]
    end
    
    client --> gateway
    route1 --> svc1
    route2 --> svc2
    route3 --> svc3
```

## kaos-26-memory-architecture

**Ours**

![kaos-26-memory-architecture, by our engine](out/kaos/kaos-26-memory-architecture.png)

**The library, merman**

![kaos-26-memory-architecture, by merman](out/kaos-merman/kaos-26-memory-architecture.png)

**The source**

```mermaid
graph LR
  subgraph agent["Agent pod"]
    rt["Runtime (pais)<br/>RemoteMemory client"]
  end
  subgraph svc["Memory service (MemoryStore)"]
    st["Short-term window<br/>(relational)"]
    mt["Medium-term digest<br/>(relational)"]
    lt["Long-term facts<br/>(Mem0 → vector store)"]
  end
  store[("Storage<br/>local: SQLite + Chroma<br/>external: Postgres + pgvector")]
  rt -->|recall / write / forget| svc
  st --- store
  mt --- store
  lt --- store
```

## kaos-27-overview

**Ours**

![kaos-27-overview, by our engine](out/kaos/kaos-27-overview.png)

**The library, merman**

![kaos-27-overview, by merman](out/kaos-merman/kaos-27-overview.png)

**The source**

```mermaid
flowchart TB
    subgraph api["Kubernetes API Server"]
        crd1["Agent CRD"]
        crd2["ModelAPI CRD"]
        crd3["MCPServer CRD"]
        crd4["MemoryStore CRD"]
    end
    
    subgraph controller["Agentic Operator Controller Manager<br/>(kaos-system namespace)"]
        ar["AgentReconciler"]
        mr["ModelAPIReconciler"]
        mcpr["MCPServerReconciler"]
        msr["MemoryStoreReconciler"]
        aibr["AIB token-exchange reflector"]
    end
    
    subgraph user["User Namespace"]
        ad["Agent Deployment<br/>+ Service<br/>+ ConfigMap"]
        md["ModelAPI Deploy<br/>+ Service<br/>+ ConfigMap"]
        mcpd["MCPServer Deploy<br/>+ Service"]
        msd["Memory Service Deploy<br/>+ Service<br/>(+ PVC / PDB)"]
    end
    
    crd1 --> ar
    crd2 --> mr
    crd3 --> mcpr
    crd4 --> msr
    AIB["AIB admin API"] --> aibr
    
    ar --> ad
    mr --> md
    mcpr --> mcpd
    msr --> msd
    aibr --> egress["Generated egress Backends<br/>+ HTTPRoutes + ext_proc policies"]
```

## kaos-28-overview

**Ours**

![kaos-28-overview, by our engine](out/kaos/kaos-28-overview.png)

**The library, merman**

![kaos-28-overview, by merman](out/kaos-merman/kaos-28-overview.png)

**The source**

```mermaid
flowchart LR
    Agent -->|requires| ModelAPI["ModelAPI (must be Ready)"]
    Agent -.->|optional| MCPServers["MCPServer[] (must be Ready)"]
    Agent -.->|optional| Peers["Agent[] (peer agents, must be Ready)"]
    Agent -.->|optional| MemoryStore["MemoryStore (gates initial start; degrades after)"]
    MemoryStore -->|requires| MemModels["ModelAPI[] (summarization + embedding)"]
```

## kaos-29-a2a-tasks

**Ours**

![kaos-29-a2a-tasks, by our engine](out/kaos/kaos-29-a2a-tasks.png)

**The library, merman**

![kaos-29-a2a-tasks, by merman](out/kaos-merman/kaos-29-a2a-tasks.png)

**The source**

```mermaid
stateDiagram-v2
    [*] --> submitted
    submitted --> working
    submitted --> canceled
    submitted --> failed
    working --> completed
    working --> failed
    working --> canceled
    completed --> [*]
    failed --> [*]
    canceled --> [*]
```

## kaos-30-agentic-loop

**Ours**

![kaos-30-agentic-loop, by our engine](out/kaos/kaos-30-agentic-loop.png)

**The library, merman**

![kaos-30-agentic-loop, by merman](out/kaos-merman/kaos-30-agentic-loop.png)

**The source**

```mermaid
flowchart TB
    start["1. Build message history<br/>from memory + user input"]
    run["2. pydantic_ai.Agent.run()<br/>with UsageLimits"]
    tools{"Tool calls<br/>needed?"}
    exec["Execute tools<br/>(MCP or delegation)"]
    done["3. Return final response<br/>Persist to memory"]

    start --> run
    run --> tools
    tools -->|Yes| exec
    exec --> run
    tools -->|No| done
```

## kaos-31-autonomous

**Ours**

![kaos-31-autonomous, by our engine](out/kaos/kaos-31-autonomous.png)

**The library, merman**

![kaos-31-autonomous, by merman](out/kaos-merman/kaos-31-autonomous.png)

**The source**

```mermaid
graph TD
    A[Trigger] -->|Startup| B1[AutonomousConfig]
    A -->|A2A SendMessage| B2[TaskBudgets]
    B1 --> C[TaskManager.submit_autonomous]
    B2 --> C
    C --> D[asyncio.create_task]
    D --> E[_execute_autonomous]
    E --> F{Check Mode}
    F -->|Continuous| G[Run iteration]
    F -->|Async Task| H{Check Budgets}
    H -->|OK| G
    G --> I{Tool calls?}
    I -->|Yes, Continuous| G
    I -->|Yes, Async| H
    I -->|No, Async| J[Task Completed]
    I -->|No, Continuous| G
    H -->|Exceeded| K[Budget Exhausted]
```

## kaos-32-mcp-tools

**Ours**

![kaos-32-mcp-tools, by our engine](out/kaos/kaos-32-mcp-tools.png)

**The library, merman**

![kaos-32-mcp-tools, by merman](out/kaos-merman/kaos-32-mcp-tools.png)

**The source**

```mermaid
flowchart TB
    subgraph agent["Agent (Pydantic AI)"]
        pydantic["pydantic_ai.Agent<br/>• MCP servers as toolsets<br/>• Native tool discovery"]
    end
    
    subgraph mcp["MCP Server (FastMCP)"]
        fastmcp["FastMCP<br/>• /mcp → Streamable HTTP<br/>• /health → Health check"]
    end
    
    agent -->|"MCP Protocol (Streamable HTTP)"| mcp
```

## kaos-33-overview

**Ours**

![kaos-33-overview, by our engine](out/kaos/kaos-33-overview.png)

**The library, merman**

![kaos-33-overview, by merman](out/kaos-merman/kaos-33-overview.png)

**The source**

```mermaid
flowchart TB
    subgraph server["AgentServer (FastAPI)"]
        health["GET /health, /ready"]
        a2a["GET /.well-known/agent.json"]
        chat["POST /v1/chat/completions"]
        mem_ep["GET /memory/events, /sessions"]
    end

    subgraph agent["KAOS Agent (wraps pydantic_ai.Agent)"]
        pydantic["pydantic_ai.Agent<br/>• Native tool calling<br/>• Agentic loop<br/>• Streaming"]
        memory["Memory Bridge<br/>• KAOS events ↔ Pydantic AI messages<br/>• LocalMemory / RemoteMemory / NullMemory"]
        delegation["Delegation Tools<br/>• delegate_to_{name}<br/>• Context forwarding"]
        mcp["MCP Toolsets<br/>• MCPServerStreamableHTTP"]
    end

    subgraph external["External Services"]
        model["ModelAPI (Ollama/LiteLLM)"]
        mcpsrv["MCP Servers"]
        peers["Peer Agents"]
    end

    chat --> pydantic
    pydantic --> model
    pydantic --> mcp
    mcp --> mcpsrv
    delegation --> peers
    pydantic --> memory
```

## kaos-34-overview

**Ours**

![kaos-34-overview, by our engine](out/kaos/kaos-34-overview.png)

**The library, merman**

![kaos-34-overview, by merman](out/kaos-merman/kaos-34-overview.png)

**The source**

```mermaid
flowchart LR
    A[Agent pod] -->|x-agent-authorization| G[Envoy Gateway]
    G -->|JWT verification| J[Issuer JWKS]
    G -->|gRPC ext_authz| P[kaos-pdp / OPA]
    C[Policy ConfigMap] -->|policy.rego + data.json| P
    P -->|allow or deny| G
    G -->|allowed requests| R[Agent, MCPServer, ModelAPI, or MemoryStore]
```

## kaos-35-walkthrough-auth

**Ours**

![kaos-35-walkthrough-auth, by our engine](out/kaos/kaos-35-walkthrough-auth.png)

**The library, merman**

![kaos-35-walkthrough-auth, by merman](out/kaos-merman/kaos-35-walkthrough-auth.png)

**The source**

```mermaid
flowchart LR
    C[Agent request] -->|Authorization + x-agent-authorization| G[Envoy Gateway]
    G -->|agent and user JWT providers| J[JWT verification]
    G -->|gRPC ext_authz| P[kaos-pdp / OPA]
    D[policy.rego + data.json] --> P
    P -->|allow or deny| G
    G -->|allowed request| R[Target resource]
```

## kaos-36-server-readme

**Ours**

![kaos-36-server-readme, by our engine](out/kaos/kaos-36-server-readme.png)

**The library, merman**

![kaos-36-server-readme, by merman](out/kaos-merman/kaos-36-server-readme.png)

**The source**

```mermaid
graph TD
    Client([Client]) -->|POST /v1/chat/completions| Server[AgentServer]

    subgraph PAIS["🥧 PAIS"]
        Server --> Agent[Pydantic AI Agent]
        Server --> Memory[(Memory<br/>Local / Remote)]
        Agent --> Delegation[DelegationToolset]
        Agent --> MCP[MCP Toolsets]
    end

    Agent -->|LLM calls| ModelAPI[Model API]
    Delegation -->|HTTP| SubAgent([Sub-Agents])
    MCP -->|Streamable HTTP| MCPSrv([MCP Tool Servers])

    Server -->|GET /health /ready| K8s([Kubernetes])
    Server -->|GET /.well-known/agent.json| A2A([A2A Discovery])
```
