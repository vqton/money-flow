# Feature Specification: Reliable Local Boot, Root Redirect & Frontend Error Boundary

**Feature Branch**: `036-dev-boot-and-error-boundary`  
**Created**: 2026-12-31  
**Status**: Draft  
**Input**: User description: "Eliminate blank pages and confusing 404s during local startup: wait for both API and UI readiness before auto-opening the browser, bind frontend dev server consistently on IPv4/localhost, render a graceful recovery screen on uncaught UI errors instead of a blank page, and provide a helpful root landing/redirect when visiting the backend root URL."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Graceful Frontend Recovery Instead of Blank White Screen (Priority: P1)

As a user or developer opening the web application, if an unexpected runtime error occurs during startup or rendering, I want to see a clear Vietnamese error message with a one-click "Tải lại trang" recovery button instead of a silent blank white page.

**Why this priority**: A silent white screen gives zero feedback and makes users think the app is broken or frozen.

**Independent Test**: Can be tested independently by rendering a child component that throws an error inside the root ErrorBoundary and verifying the fallback UI displays the error notice and reload button.

**Acceptance Scenarios**:

1. **Given** an unexpected rendering error occurs in the application tree, **When** the root boundary catches it, **Then** the user sees a clear error title, message summary, and a "Tải lại trang" action button instead of an empty page.
2. **Given** normal application startup, **When** no rendering error occurs, **Then** the ErrorBoundary renders the application transparently with zero visual overhead.

---

### User Story 2 - Synchronized Dev Launcher & Consistent Localhost Binding (Priority: P1)

As a developer or tester launching the app locally with the 1-click launcher, I want the launcher to wait until both the backend service and frontend UI are ready before opening the browser, and I want both `localhost` and `127.0.0.1` to resolve consistently on Windows without IPv6 mismatch.

**Why this priority**: Opening the browser while the backend is still compiling causes initial auth checks to fail and can leave stale/blank tabs.

**Independent Test**: Can be tested independently by inspecting/running the launcher readiness check and confirming the browser auto-open waits for both backend health and frontend root URLs to respond `200 OK`, and the frontend binds consistently to IPv4 `127.0.0.1`.

**Acceptance Scenarios**:

1. **Given** the user runs the 1-click launcher with auto-open enabled, **When** the frontend starts faster than the backend, **Then** the browser does not open until both backend health and frontend UI respond `200 OK`.
2. **Given** a Windows browser resolving `localhost` or `127.0.0.1`, **When** the user navigates to the frontend port, **Then** the frontend responds consistently without IPv6 connection refused errors.

---

### User Story 3 - Helpful Backend Root Landing (`/` on API Port) (Priority: P2)

As a user who accidentally opens the backend port root URL directly in a browser, I want to see a clear status/redirect page pointing me to the UI URL instead of a raw browser `404` error page.

**Why this priority**: Prevents confusion when users click `127.0.0.1:8080` from terminal startup logs.

**Independent Test**: Can be tested independently by requesting `GET /` on the backend server and verifying it returns `200 OK` with helpful HTML status/link or redirect to the frontend URL without affecting `/api/v1/*` routes.

**Acceptance Scenarios**:

1. **Given** a user opens the backend root URL `/` in a browser, **When** the request arrives, **Then** the server returns `200 OK` with a clear Vietnamese status page and clickable link to the web UI (`http://localhost:5173`).

---

### Edge Cases

- What happens if the backend takes longer than the launcher wait timeout to compile? The launcher exits its background wait cleanly without hanging the foreground dev server.
- What happens if an API route under `/api/v1/*` does not exist? It still returns standard JSON/404 status — the root `/` handler only matches exact `/`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The frontend application MUST wrap its root tree in an `ErrorBoundary` component displaying a Vietnamese recovery screen ("Đã xảy ra lỗi hiển thị") and a reload button ("Tải lại trang") on uncaught render errors.
- **FR-002**: The frontend dev server MUST bind on IPv4 `127.0.0.1` cleanly so both `http://localhost:5173` and `http://127.0.0.1:5173` behave identically.
- **FR-003**: The 1-click launcher's browser auto-open routine MUST verify both backend health and frontend UI readiness before launching the browser.
- **FR-004**: The backend server MUST serve a lightweight `GET /` landing page returning `200 OK` with service status and a direct link to the UI URL (`http://localhost:5173`), leaving all `/api/v1/*` endpoints unchanged.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of uncaught React render errors display a human-readable recovery UI instead of a blank white screen.
- **SC-002**: `GET /` on the backend returns `200 OK` with clear navigation guidance to the frontend UI.
- **SC-003**: Launching via the 1-click script with `-Open` opens the browser only after both backend health and frontend UI return `200 OK`.

## Assumptions

- Local development uses `127.0.0.1:8080` for the backend API and `127.0.0.1:5173` for the Vite dev UI.
- Production deployments serve built static assets or sit behind a reverse proxy on `/`.
