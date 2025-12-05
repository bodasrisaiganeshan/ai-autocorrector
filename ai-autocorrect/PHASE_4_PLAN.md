# Phase 4: Visual Dashboard

## Overview
Build a React-based web dashboard for real-time code analysis visualization and interactive fix application.

## Goals
1. React + Vite frontend
2. WebSocket integration for real-time updates
3. Interactive code visualization
4. Fix application UI
5. Code health metrics and charts
6. File hotspot visualization

## Timeline: 2-3 weeks

---

## Step 1: Architecture Design

### Tech Stack
```
Frontend:
├── React 18 (UI framework)
├── Vite (build tool)
├── Chart.js (visualization)
├── Monaco Editor (code editor)
├── TailwindCSS (styling)
└── WebSocket Client (real-time)

Backend:
├── Rust WebSocket Server (tokio-tungstenite)
├── REST API (warp/axum)
├── JSON serialization (serde_json)
└── File watching (notify)
```

### Dashboard Features
```
┌─────────────────────────────────────────────────┐
│  AI-Autocorrect Dashboard                       │
├─────────────────────────────────────────────────┤
│  [Upload] [Analyze] [Auto-Fix] [Settings]      │
├──────────────┬──────────────────────────────────┤
│              │                                  │
│  File List   │   Code Editor (Monaco)          │
│  ├─ main.c   │   ┌──────────────────────────┐  │
│  ├─ util.c   │   │ 1  #include <stdio.h>   │  │
│  └─ test.c   │   │ 2  int main() {         │  │
│              │   │ 3    gets(buffer);  ⚠️  │  │
│              │   └──────────────────────────┘  │
│              │                                  │
├──────────────┴──────────────────────────────────┤
│  Issues Found: 5  │  Critical: 2  │  Fixed: 1  │
├─────────────────────────────────────────────────┤
│  [Chart: Issue Distribution] [Health Score: 72%]│
└─────────────────────────────────────────────────┘
```

---

## Step 2: Backend API Server

### Rust API Endpoints

```rust
// HTTP REST API
GET  /api/health          -> Server status
POST /api/analyze         -> Analyze file
POST /api/fix             -> Apply fixes
GET  /api/files           -> List analyzed files
GET  /api/diagnostics/:id -> Get diagnostics

// WebSocket
WS   /ws                  -> Real-time updates
```

### WebSocket Messages

```json
// Client -> Server
{
  "type": "analyze",
  "file": "test.c",
  "content": "..."
}

// Server -> Client
{
  "type": "diagnostics",
  "issues": [
    {
      "line": 12,
      "severity": "critical",
      "message": "Unsafe gets()",
      "fix": "fgets(buffer, sizeof(buffer), stdin)"
    }
  ]
}
```

---

## Step 3: Implementation Tasks

### Week 1: Backend API

**Day 1-2: WebSocket Server**
- Add `warp` or `axum` for HTTP server
- Add `tokio-tungstenite` for WebSocket
- Implement basic endpoints
- Test with Postman/curl

**Day 3-4: Analysis Integration**
- Connect API to existing analyzer
- Serialize diagnostics to JSON
- Real-time progress updates
- Error handling

**Day 5: File Management**
- Upload file handling
- Store analyzed results
- File list API
- Cleanup old files

### Week 2: Frontend

**Day 1-2: React Setup**
- Create Vite + React project
- Setup TailwindCSS
- Create component structure
- Setup routing

**Day 3-4: Core Components**
- File upload component
- Code editor (Monaco)
- Issue list component
- Fix preview component

**Day 5: WebSocket Client**
- Connect to backend
- Real-time updates
- Loading states
- Error handling

### Week 3: Visualization

**Day 1-2: Charts**
- Issue distribution chart (Chart.js)
- Code health score
- Timeline of fixes
- Severity breakdown

**Day 3-4: Interactive Features**
- Click to view issue
- Apply fix button
- Diff viewer
- History tracking

**Day 5: Polish**
- Responsive design
- Dark mode
- Animations
- Performance optimization

---

## Step 4: Quick Start Implementation

Let's start with a minimal working version:

### 4.1: Backend Server Module

```rust
// src/server/mod.rs
pub mod api;
pub mod websocket;

use warp::Filter;

pub async fn start_server() {
    let api = api::routes();
    let ws = websocket::routes();
    
    let routes = api.or(ws);
    
    warp::serve(routes)
        .run(([127, 0, 0, 1], 3030))
        .await;
}
```

### 4.2: Simple React Dashboard

```jsx
// dashboard/src/App.jsx
import { useState } from 'react'
import CodeEditor from './components/CodeEditor'
import IssueList from './components/IssueList'
import FixButton from './components/FixButton'

function App() {
  const [issues, setIssues] = useState([])
  const [code, setCode] = useState('')
  
  const analyzeCode = async () => {
    const response = await fetch('/api/analyze', {
      method: 'POST',
      body: JSON.stringify({ code }),
    })
    const data = await response.json()
    setIssues(data.diagnostics)
  }
  
  return (
    <div className="dashboard">
      <h1>AI-Autocorrect Dashboard</h1>
      <CodeEditor value={code} onChange={setCode} />
      <button onClick={analyzeCode}>Analyze</button>
      <IssueList issues={issues} />
    </div>
  )
}
```

---

## Step 5: Phased Approach

### Phase 4A: Minimal Dashboard (Week 1)
- Basic HTTP server
- Simple React UI
- File upload
- Display diagnostics

### Phase 4B: Interactive Features (Week 2)
- WebSocket integration
- Real-time analysis
- Apply fix button
- Code highlighting

### Phase 4C: Visualization (Week 3)
- Charts and graphs
- Health metrics
- Timeline
- Hotspot map

---

## Success Criteria

### Must Have
- [ ] HTTP server running
- [ ] File upload working
- [ ] Analysis results displayed
- [ ] Basic UI responsive
- [ ] WebSocket connection

### Nice to Have
- [ ] Real-time updates
- [ ] Interactive charts
- [ ] Apply fixes from UI
- [ ] Dark mode
- [ ] Code diff viewer

---

## Let's Start!

We'll build incrementally:
1. First: Add HTTP server to Rust backend
2. Then: Create basic React frontend
3. Then: Connect them via API
4. Finally: Add visualization

Ready to implement Phase 4A?
