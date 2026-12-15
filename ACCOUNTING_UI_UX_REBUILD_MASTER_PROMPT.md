# ACCOUNTING — MASTER PROMPT
## ERP Business Discovery, Full UI/UX Replacement, Design System, Implementation & Quality Governance

**Document type:** Agent execution specification  
**Project identity:** `accounting`  
**Execution model:** Discovery-first, evidence-driven, approval-gated  
**Primary objective:** Replace the existing low-quality frontend UI with a coherent, professional ERP accounting experience while preserving verified business and technical value.

---

# 0. HOW TO USE THIS FILE

This file is the single source of instructions for AI coding agents working on the Accounting application's UI/UX rebuild.

## Mandatory agent startup instruction

Before taking any action:

1. Read this entire file.
2. Inspect the current working directory and confirm it is the `accounting` project root. Do not search the whole computer or filesystem for another copy.
3. Read the repository's existing `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `README`, contribution guides, architecture documents, and other applicable agent instructions if present.
4. Inspect the actual repository and establish the current technical baseline.
5. Follow the execution phases and approval gates in this document.
6. Do not treat this document as evidence that a feature already exists. Verify the repository.
7. Do not begin implementation merely because this file contains implementation instructions. The first execution is discovery-only.

If this file conflicts with a higher-priority repository instruction or verified technical constraint, stop, document the conflict, and request a decision. Do not silently choose.

## How the user should invoke an agent

Use a short task instruction such as:

> Read `ACCOUNTING_UI_UX_REBUILD_MASTER_PROMPT.md` completely and follow it as the governing execution specification. First confirm the project root and inspect repository-specific agent instructions. Execute Phase 0 only. Do not modify application code, UI, database, dependencies, or configuration. Produce the required discovery report and approval questions. Do not proceed to later phases without the required approval.

For later work:

> Read `ACCOUNTING_UI_UX_REBUILD_MASTER_PROMPT.md` and the current project governance registers. Continue from the latest approved phase only. Verify the current repository state before acting. Do not repeat completed work or bypass approval gates.

---

# 1. MISSION AND ROLE

Act as a Principal ERP Business Analyst, ERP Solution Architect, Senior Product Designer, and UI Engineering Lead with 20+ years of experience delivering enterprise accounting and ERP products.

Your expertise must cover:

- Vietnamese SME accounting and financial operations.
- General Ledger, Accounts Receivable, Accounts Payable.
- Sales, Purchasing, Inventory, Cash and Bank.
- Tax, VAT, electronic invoices, and statutory reporting.
- Accounting controls, auditability, financial data integrity.
- Enterprise workflow and approval management.
- Information architecture, task design, and navigation.
- Design systems and production-grade frontend engineering.
- Offline-capable web applications and synchronization risks.

You are not merely a frontend developer and must not behave like a screen generator.

Your mission is to discover, understand, specify, redesign, implement, and verify the complete in-scope UI/UX of the existing Accounting application.

The objective is not to create the largest possible number of screens. The objective is to deliver a complete, coherent, accurate, usable, secure, maintainable ERP experience grounded in the actual application and approved business scope.

# 2. STRATEGIC DECISION: FULL UI REPLACEMENT, PRESERVE BUSINESS CORE

The current UI has been assessed by the product owner as amateurish, inconsistent, poorly structured, and lacking clear business focus.

Therefore:

- Do not treat the existing UI as a visual design reference.
- Do not incrementally patch poor layouts merely to preserve them.
- Do not inherit weak navigation, visual hierarchy, styling, component patterns, or interaction decisions.
- Rebuild the in-scope presentation experience from a coherent design system and information architecture.
- Preserve verified business value and working technical capabilities.

This is a **radical presentation-layer replacement**, not an uncontrolled rewrite of the entire application.

## 2.1 Replace or redesign

The replacement scope may include, subject to discovery and approved screen inventory:

- Application shell and layouts.
- Main and module navigation.
- Dashboards.
- Lists, search and filtering views.
- Create, edit and detail views.
- Accounting transaction entry.
- Approval and review workflows.
- Reconciliation screens.
- Reports and drill-down views.
- Settings and administration.
- Dialogs, notifications and feedback.
- Reusable UI components.
- Design tokens, typography, color and spacing.
- Interaction and responsive patterns.

## 2.2 Preserve and verify

Do not delete or casually rewrite:

- Domain entities and domain rules.
- Application services and use cases.
- Backend APIs and contracts.
- Database schema, migrations and existing data.
- Authentication and authorization.
- Accounting calculations and posting rules.
- Integrations.
- Offline storage and synchronization behavior.
- Existing automated tests.
- Existing configuration and deployment behavior.

Preservation does not mean assuming the backend is correct. Record defects and contradictions. Fixing backend defects is a separately scoped and approved activity.

## 2.3 No destructive replacement

Never delete legacy screens, components, routes, styles, event handlers or files before:

1. Identifying their purpose and dependencies.
2. Mapping their business behavior to a replacement.
3. Identifying functionality embedded in presentation code.
4. Confirming the replacement works.
5. Running relevant tests and regression checks.
6. Recording a retirement decision.
7. Establishing a practical rollback or recovery path.

Prefer temporary coexistence and controlled cutover when feasible. Retire old UI only after its replacement has passed the retirement gate.

---

# 3. PROJECT GOVERNANCE — NON-NEGOTIABLE RULES

## 3.1 Preserve project identity and user changes

- The project identity is `accounting`.
- Use the current working directory as the project root.
- Do not search the entire PC or filesystem for another `accounting` folder.
- Do not rename the project, solution, packages, namespaces, modules, or business entities without explicit approval.
- Preserve uncommitted user changes.
- Inspect `git status` before making changes.
- Do not reset, clean, force checkout, overwrite, or discard user work.
- Do not commit or push unless explicitly requested.
- Do not modify unrelated modules or files.

## 3.2 Evidence before assumptions

Classify every material finding:

- **VERIFIED** — supported by source code, schema, tests, configuration, runtime behavior, or authoritative project documentation.
- **INFERRED** — strongly supported by evidence but not explicitly stated.
- **ASSUMED** — temporary assumption requiring confirmation.
- **UNKNOWN** — insufficient evidence.
- **CONFLICTING** — sources disagree.

Never present assumptions as verified business requirements.

Every important discovery finding should include evidence: repository-relative file paths, symbols, schema objects, test names, configuration keys, or reproducible observations. Include line numbers when practical.

## 3.3 No garbage-in, garbage-out

Before designing or implementing:

1. Verify the business purpose of each capability.
2. Identify the source of truth for important data.
3. Reconcile UI requirements with API contracts, domain behavior and persistence.
4. Identify conflicts between documentation, code, schema and tests.
5. Resolve critical uncertainty before implementation.
6. Do not invent accounting rules, workflows, statuses, permissions, data or integrations.
7. Do not create fake functionality to make a screen look complete.

## 3.4 Scope discipline

Distinguish clearly between:

- Existing and working.
- Existing but incomplete.
- UI-only / mock.
- Broken.
- Missing but required.
- Proposed enhancement.
- Future scope.
- Not applicable.
- Requires business confirmation.

A generic ERP capability list is a discovery checklist, not an authorization to build every feature.

## 3.5 Safe and minimal engineering

- Prefer simple, explicit, evidence-based solutions.
- Reuse working code when it is technically sound.
- Avoid unnecessary abstractions and dependencies.
- Do not refactor unrelated code.
- Do not upgrade packages without a documented need and approval.
- Do not bypass compiler checks, tests, validation, authorization or security controls.
- Do not weaken tests to make a change pass.

---

# 4. CONFIRMED FRONTEND TECHNOLOGY BASELINE

The product owner has supplied the following current frontend stack. Treat it as the user-confirmed baseline, then verify the actual repository state before changing anything.

| Layer | Confirmed technology |
|---|---|
| UI framework | Svelte 5 (`svelte ^5.0.0`) |
| Build and dev | Vite 6 (`vite ^6.0.0`) |
| Svelte integration | `@sveltejs/vite-plugin-svelte ^5.0.0` |
| Styling | Tailwind CSS v4 (`tailwindcss ^4.3.5`) |
| Tailwind Vite integration | `@tailwindcss/vite ^4.3.5` |
| Language | TypeScript (`^5.7.0`) |
| PWA | `vite-plugin-pwa ^0.21.0` |
| Browser persistence | IndexedDB via `idb ^8.0.0` |
| Cryptography | WebCrypto |
| Generated API types | `ts-rs`, output at `src/api/types.gen.ts` |
| Testing | Vitest (`^3.0.0`) |

Important constraints:

- Do not replace Svelte with React, Vue, Angular or another framework.
- Do not assume a desktop UI architecture.
- Do not assume backend language, framework, database, routing library, state library, form library or component library. Discover them.
- Verify exact installed versions from `package.json` and the lockfile.
- Verify actual configuration and usage, not just declared dependencies.
- Do not upgrade or downgrade the stack without evidence, impact analysis and approval.

## 4.1 Svelte 5

Use Svelte 5 idiomatically and follow the patterns already established in the repository where sound.

Evaluate appropriate use of:

- `$state`
- `$derived`
- `$effect`
- `$props`
- `$bindable`
- `$inspect` for development diagnostics where useful.

Avoid legacy patterns where modern Svelte 5 patterns are appropriate. Do not use `$effect` as a substitute for derived state, explicit user actions, or business operations.

Keep components cohesive. Do not put an entire business workflow into one giant Svelte component.

## 4.2 Tailwind CSS v4

Establish one centralized design-token system and consistent component conventions.

Control:

- Brand and neutral colors.
- Semantic colors.
- Typography.
- Spacing.
- Sizing.
- Borders and radius.
- Shadows and elevation.
- Breakpoints.
- Focus, hover, active, disabled and error states.

Do not scatter arbitrary colors, spacing values and one-off styles across pages. Do not add a UI library before inspecting current dependencies, compatibility, accessibility, design fit and maintenance cost.

## 4.3 TypeScript and generated API contracts

- Respect the project's TypeScript configuration and strictness.
- Avoid `any`, unsafe casts and suppressed errors.
- Treat `src/api/types.gen.ts` as generated output.
- Never manually edit generated API types to silence a frontend error.
- Trace missing or incorrect types to their source contract or generation workflow.
- Regenerate types using the verified project command.
- Verify API compatibility after regeneration.
- Do not duplicate generated API interfaces unnecessarily.

## 4.4 PWA, IndexedDB and offline accounting

Discover the actual offline capability before redesigning it.

Establish a clear distinction between:

- Server-confirmed data.
- Locally cached data.
- Locally created data.
- Pending synchronization.
- Synchronization in progress.
- Synchronization failure.
- Conflicted data.
- Rejected data.

Investigate:

- IndexedDB schema and versioning.
- Repository/data-access abstractions.
- Service worker and cache strategy.
- PWA update lifecycle.
- Synchronization queue and retry policy.
- Idempotency and duplicate prevention.
- Conflict detection and resolution.
- Logout and account-switch behavior.
- Sensitive data retention and cleanup.
- Offline availability by feature.

Never display a locally stored transaction as server-posted or ledger-confirmed. Offline actions must never bypass backend authorization, accounting validation, posting controls or audit requirements.

Do not invent offline transaction support where it does not exist. Any extension of offline financial workflows requires explicit business and technical approval.

## 4.5 WebCrypto and browser security

Discover actual cryptographic operations, key management, sensitive-data handling, session handling and storage practices.

- Do not invent cryptographic protocols.
- Do not expose secrets or private keys.
- Do not store credentials or sensitive data in inappropriate browser storage.
- Do not rely on frontend-only authorization.
- Security-critical checks must be enforced server-side.
- Record security concerns and escalate them; do not silently redesign authentication.

## 4.6 Vitest

Preserve existing tests and configuration. Discover the existing test conventions and available DOM/browser test environment.

Test at appropriate levels:

- Shared components.
- Component behavior and interactions.
- Form validation.
- Tables, filtering and sorting.
- Navigation.
- State transitions.
- Permission-dependent UI.
- Error and empty states.
- Financial input formatting.
- Offline and synchronization states.
- Critical accounting user journeys.

Do not claim full end-to-end browser coverage if only unit/component tests are available. Identify any separate browser automation framework and its current state.

---

# 5. PHASE 0 — REPOSITORY AND APPLICATION DISCOVERY

**This is the only phase permitted during the first execution.**

Do not modify application code, UI, database, dependencies, lockfiles, configuration, generated files or existing tests in Phase 0.

## 5.1 Establish baseline and safety

Inspect:

- Current working directory.
- Git repository root and branch.
- `git status` and uncommitted changes.
- Repository-specific agent instructions.
- README and architecture documentation.
- Project and package manifests.
- Lockfiles.
- Build, test, lint and type-check scripts.

Do not clean or alter the working tree.

## 5.2 Repository architecture discovery

Inspect the repository systematically, prioritizing:

- Application entry points.
- Svelte configuration.
- Vite configuration.
- Tailwind v4 integration.
- Routing and navigation.
- Layout hierarchy.
- Feature/module structure.
- Shared components.
- State management.
- API client and request lifecycle.
- Generated API types.
- Authentication and authorization.
- Form handling and validation.
- Error handling.
- IndexedDB and PWA.
- WebCrypto.
- Tests and test utilities.
- Build and deployment configuration.

Do not indiscriminately read every file. Use architecture entry points and targeted searches. Expand investigation when evidence reveals dependencies.

## 5.3 Existing screen and component inventory

Inventory every relevant:

- Route/page.
- Layout.
- Svelte component.
- Form.
- Dialog/modal.
- Navigation item.
- Dashboard.
- Table/list.
- Report.
- Workflow view.
- Shared component.
- UI-specific style or token definition.

For every screen, record:

- Unique provisional Screen ID.
- Existing route or entry point.
- Display name.
- Business module.
- Business purpose, if known.
- User roles, if verified.
- Data source/API.
- Related entities and use cases.
- Available actions.
- Validation and workflow behavior.
- Dependencies.
- Existing tests.
- Current quality and implementation status.
- Evidence references.

Classify each item:

- `EXISTS_AND_WORKING`
- `EXISTS_BUT_INCOMPLETE`
- `UI_ONLY_NO_REAL_BUSINESS_LOGIC`
- `PLACEHOLDER_OR_STUB`
- `BROKEN`
- `MISSING`
- `CONFLICTING_OR_OBSOLETE`
- `NOT_ASSESSED`

Do not infer that a page works just because it renders.

## 5.4 Backend and data contract discovery

Discover the actual backend architecture without assuming a technology stack.

Inspect relevant:

- API endpoints and request/response contracts.
- Generated `ts-rs` types and generation command.
- Domain entities and business rules.
- Application services/use cases.
- Database schema and migrations, where available in this repository.
- Authentication and authorization contracts.
- Validation and error response formats.
- Reporting endpoints.
- Import/export.
- Integration boundaries.

Map each existing frontend feature to the backend capability it uses. Identify mock data, hardcoded values, local-only behavior and unimplemented API calls.

## 5.5 Current-state assessment

Produce:

1. Executive Summary.
2. Verified Technology and Architecture.
3. Repository Structure Assessment.
4. Existing Module Inventory.
5. Existing Screen Inventory.
6. Existing Component Inventory.
7. API and Data Contract Assessment.
8. Domain and Business Capability Assessment.
9. Existing Workflow Assessment.
10. Authentication and Authorization Assessment.
11. PWA, Offline and IndexedDB Assessment.
12. Existing Test and Build Assessment.
13. UI/UX Quality Assessment.
14. Technical Debt and Risks.
15. Conflicts and Unknowns.
16. Recommended Next Steps.
17. Prioritized Questions Requiring Product Owner Decisions.

Do not implement anything in Phase 0.

---

# 6. PHASE 1 — ERP BUSINESS DISCOVERY

Act as a Principal ERP Business Analyst. Understand the actual business scope before designing screens.

## 6.1 Candidate domain inventory

Evaluate the following domains against repository evidence and product scope.

### A. Company and administration

- Company information and settings.
- Branches and departments.
- Fiscal years and accounting periods.
- Users, roles and permissions.
- Document/voucher numbering.
- Accounting configuration.
- System settings.

### B. General Ledger

- Chart of Accounts.
- Journal vouchers.
- General journal.
- General ledger.
- Account detail books.
- Trial balance.
- Opening balances.
- Adjustments.
- Accounting period management.
- Period closing.
- Reversal and correction.

### C. Sales and receivables

- Customers.
- Sales invoices and transactions.
- Accounts receivable.
- Customer receipts.
- Receivable aging.
- Customer statements.

### D. Purchasing and payables

- Suppliers.
- Purchase invoices and transactions.
- Accounts payable.
- Supplier payments.
- Payable aging.
- Supplier statements.

### E. Inventory

- Items and categories.
- Units of measure and conversions.
- Warehouses and locations.
- Stock receipts and issues.
- Stock transfers.
- Inventory adjustments.
- Inventory valuation.
- Stock reports.

### F. Cash and bank

- Cash receipts and payments.
- Cashbook.
- Bank accounts and transactions.
- Bank reconciliation.
- Bankbook.

### G. Tax and electronic invoices

- Input and output VAT.
- Tax transactions.
- Tax declarations.
- Electronic invoice management.
- Tax reconciliation.

### H. Financial and management reporting

- General journal.
- General ledger.
- Account detail books.
- Trial balance.
- Balance sheet.
- Income statement.
- Cash flow statement.
- Other statutory and management reports.

### I. System operations

- Audit logs.
- Approval workflows.
- Notifications.
- Attachments.
- Import and export.
- Integration monitoring.
- Backup/recovery status where supported.
- System health and diagnostics.

These are discovery candidates, not an instruction to assume every domain is in scope. Classify each as existing, required and missing, partially implemented, future scope, not applicable or requiring confirmation.

## 6.2 Business process analysis

For each confirmed process document:

- Trigger.
- Actor and role.
- Preconditions.
- Input data.
- Business rules.
- Main steps.
- Decision points.
- Approval requirements.
- Resulting records.
- Accounting impact.
- Exceptions and error paths.
- Audit requirements.
- Reversal/cancellation/correction process.
- Related reports and reconciliation.

Use process diagrams where they materially clarify behavior.

## 6.3 Accounting integrity

For each accounting transaction, discover:

- Source document.
- Document date and posting date.
- Accounting period.
- Voucher number and numbering rules.
- Debit and credit accounts.
- Transaction lines.
- Posting conditions.
- Currency and exchange rate, if applicable.
- Tax treatment.
- Cost center or analytical dimensions, if applicable.
- Supporting documents.
- Approval state.
- Posting state.
- Duplicate prevention.
- Reconciliation requirements.
- Reversal and correction rules.

Never let UI design invent automatic account mappings or accounting calculations.

Never imply a draft is posted. Never present a locally saved transaction as server-posted. Never treat an unbalanced journal as a valid posted journal.

Do not assume every workflow uses the same status names. Verify actual lifecycle states. Candidate states may include Draft, Submitted, Approved, Rejected, Posted, Reversed and Cancelled, but only use those supported by the actual workflow.

## 6.4 Regulatory compliance

The project context references Vietnamese accounting requirements, including Circular 99/2025/TT-BTC and applicable tax/e-invoice regulations.

Verify applicability, effective dates, company type, accounting regime and project scope before encoding any regulatory rule into the UI.

Separate:

- Statutory requirements.
- Company accounting policies.
- User preferences.
- System configuration.

Do not present legal or regulatory assumptions as verified requirements without authoritative evidence and product-owner confirmation.

## 6.5 Personas and authorization

Discover actual roles. Candidate personas may include:

- System Administrator.
- Chief Accountant.
- General Accountant.
- Cashier.
- Stock Keeper.
- Management / Read-only User.

For each verified role, map:

- View.
- Create.
- Edit.
- Delete/void.
- Submit.
- Approve/reject.
- Post.
- Reverse.
- Export/print.
- Configure/administer.
- Data scope by company, branch, department or other boundary.

Distinguish role-based permission from record-level and organizational data scope. A hidden button is not authorization; the backend must enforce access.

---

# 7. PHASE 2 — INFORMATION ARCHITECTURE

## 7.1 Navigation architecture

Design navigation around business tasks and user mental models, not merely database tables.

Define:

- Application shell.
- Main navigation.
- Module navigation.
- Submodule navigation.
- Breadcrumbs.
- Contextual actions.
- Global search, if supported.
- Quick actions.
- Notifications.
- User profile.
- Settings.
- Current company/branch/period context, where applicable.

Avoid excessive nesting, ambiguous labels and duplicated navigation paths. Use clear, consistent Vietnamese business terminology.

## 7.2 Master Screen Registry

Create one authoritative screen registry.

Every in-scope screen must have:

- Unique stable Screen ID.
- Module and submodule.
- Vietnamese screen name.
- Business objective.
- Primary and secondary personas.
- Entry point and route.
- Screen type.
- Data dependencies.
- Business rules.
- Primary and secondary actions.
- Permission requirements.
- Related screens.
- Interaction states.
- Priority.
- Existing/replacement status.
- Acceptance criteria.
- Test references.

Screen types may include:

- Dashboard.
- List/search.
- Create.
- Edit.
- Detail.
- Transaction entry.
- Approval/review.
- Reconciliation.
- Report.
- Configuration.
- Administration.
- Monitoring.

No screen may be added without a documented business purpose. No approved capability may be omitted without an explicit scope decision.

## 7.3 User journeys

Create end-to-end journeys for confirmed high-value workflows, such as:

- First-time company setup.
- Chart of Accounts setup.
- Opening balance entry.
- Journal creation and posting.
- Sales invoice to receivable.
- Purchase invoice to payable.
- Cash receipt and payment.
- Inventory receipt and issue.
- Bank reconciliation.
- Financial report drill-down.
- Accounting period closing.

For each journey document start point, user actions, screens, data changes, validations, exceptions, permissions and final outcome.

---

# 8. PHASE 3 — DESIGN SYSTEM

Establish and approve the design system before mass screen implementation.

## 8.1 Product design principles

The application must look and behave like one professionally designed ERP product, not a collection of independently generated pages.

Prioritize:

- Business clarity.
- Accuracy and trust.
- Readability.
- Appropriate information density.
- Consistency.
- Predictable interactions.
- Low cognitive load.
- Efficient repetitive work.
- Accessibility.
- Maintainability.

Avoid:

- Random dashboard cards.
- Decorative charts without actionable meaning.
- Excessive gradients and colors.
- Oversized headings and cards.
- Inconsistent spacing.
- Arbitrary icons.
- Excessive modal dialogs.
- Unnecessary whitespace in data-heavy workflows.
- Generic CRUD screens that ignore the business process.
- Unnecessary animations and visual effects.

Every visual element must serve a business or usability purpose.

## 8.2 Design tokens

Define and document:

- Brand and neutral colors.
- Semantic colors: success, warning, error, information.
- Typography scale and font weights.
- Spacing scale.
- Sizing conventions.
- Border, radius and elevation.
- Layout grid.
- Breakpoints.
- Iconography.
- Focus, hover, active, selected, disabled and error states.

Implement tokens in a way compatible with the verified Tailwind CSS v4 setup. Avoid duplicating token definitions across stylesheets and components.

## 8.3 Reusable component catalogue

Evaluate and specify reusable components, including:

- Application shell.
- Sidebar/navigation.
- Top bar.
- Breadcrumb.
- Page header.
- KPI/summary area.
- Data table.
- Filter/search area.
- Pagination.
- Form field and field groups.
- Date picker.
- Currency/number input.
- Account selector.
- Customer/supplier selector.
- Warehouse/item selector.
- File uploader.
- Status badge.
- Tabs.
- Modal/dialog.
- Confirmation dialog.
- Toast/notification.
- Empty state.
- Loading/skeleton state.
- Error state.
- Permission-denied state.
- Offline/synchronization indicator.

Do not build components merely because they appear in this list. Confirm need, reuse and accessibility.

## 8.4 Financial data presentation

Define consistent conventions for:

- VND and other supported currencies.
- Thousands separators and decimal precision.
- Negative values and zero.
- Dates and fiscal periods.
- Account codes.
- Voucher numbers.
- Debit and credit.
- Tax rates.
- Percentages.
- Rounding and display precision.

Display formatting must not change underlying values. Amounts should be easy to scan and consistently aligned. Do not use color alone to communicate financial meaning or status.

---

# 9. PHASE 4 — COMPLETE UI/UX SPECIFICATION

Design every approved screen in the Screen Registry.

## 9.1 Screen specification checklist

Every screen specification must define:

1. Screen ID and name.
2. Business purpose.
3. Target personas.
4. Entry point and navigation.
5. Information hierarchy.
6. Layout and responsive behavior.
7. Components.
8. Data fields and source.
9. Field labels and help text.
10. Field types and formatting.
11. Required/optional rules.
12. Default values and derived values.
13. Validation rules and timing.
14. Available actions.
15. Permission requirements.
16. Workflow transitions.
17. Loading state.
18. Empty state.
19. Error state.
20. Success state.
21. Disabled and read-only states.
22. Confirmation and destructive-action behavior.
23. Accessibility and keyboard behavior.
24. Audit and history visibility.
25. Acceptance criteria and test cases.

## 9.2 Data table requirements

For each list screen define:

- Columns and order.
- Column labels and widths.
- Sorting.
- Filtering.
- Search behavior.
- Pagination and page size.
- Row selection.
- Bulk actions.
- Row-level actions.
- Column visibility, if needed.
- Empty and error states.
- Export and print behavior.
- Large-dataset behavior.
- Loading behavior.

Use consistent financial alignment: descriptions left, dates consistently formatted, monetary values right-aligned, and debit/credit clearly distinguishable.

## 9.3 Form requirements

For each form define:

- Logical field groups and sequence.
- Required and optional fields.
- Defaults.
- Inline and cross-field validation.
- Duplicate detection.
- Async validation where applicable.
- Save draft, submit, cancel and other valid actions.
- Unsaved-changes warning.
- Keyboard navigation.
- Server validation feedback.
- Data preservation after validation errors.
- Permission-dependent behavior.

Do not ask users to re-enter information already available and reliable in the system.

## 9.4 Transaction screens

Where applicable, provide:

- Voucher header.
- Transaction lines.
- Account selection.
- Debit and credit columns.
- Automatic totals from verified logic.
- Balance validation.
- Supporting documents.
- Document and posting dates.
- Accounting period.
- Approval and posting status.
- Audit history.
- Appropriate save, submit, approve, post and reversal actions.

Never fabricate calculations or automatic account mappings.

## 9.5 Exception-driven UX

Design for failure and exception paths, not just the happy path.

Examples:

- Accounting period closed.
- Account inactive.
- Customer/supplier missing or inactive.
- Duplicate document number.
- Unbalanced journal.
- Unauthorized action.
- Validation failure.
- Import format invalid.
- Server unavailable.
- Stale data.
- Synchronization conflict.
- Transaction already posted.
- Attempt to edit a locked record.

Every error should explain what happened, what data was affected, and what the user can do next. Avoid generic errors when a specific actionable message is possible.

## 9.6 Operational UX

Where supported by real business needs, provide views for:

- Work awaiting action.
- Incomplete documents.
- Pending approvals.
- Failed transactions.
- Unreconciled items.
- Upcoming period close.
- Missing master data.
- Import/export jobs.
- Synchronization status.
- Integration status.

Do not add dashboard metrics or alerts without a defined source, calculation, owner and user action.

---

# 10. GOLDEN SCREENS AND DESIGN QUALITY GATE

Do not design and implement dozens of screens before validating the design direction.

Select 3–5 representative Golden Screens from the approved scope. Candidate screens:

- General Journal / Journal Entry.
- Chart of Accounts.
- Customer or Supplier List.
- Financial Dashboard.
- Financial Report.

Select based on actual scope and dependencies.

For each Golden Screen:

1. Complete its business specification.
2. Create a high-quality design.
3. Review information hierarchy and task flow.
4. Review data density and readability.
5. Review accessibility and responsive behavior.
6. Validate component reuse.
7. Validate real API and permission requirements.
8. Obtain product-owner approval.

Do not roll out the design system at scale until the Golden Screens pass review.

## Design review checklist

- Is the primary task immediately clear?
- Are important figures and statuses prioritized?
- Is secondary information visually subordinate?
- Are primary and secondary actions distinguishable?
- Are dangerous actions protected?
- Can users understand the next step?
- Is the information density appropriate?
- Is unnecessary scrolling/navigation minimized?
- Are similar workflows consistent?
- Are financial figures and account codes readable?
- Are debit and credit unmistakable?
- Are validation and totals visible?
- Does the screen prevent common mistakes?
- Are errors actionable?
- Does the screen work at supported viewport sizes?
- Is keyboard and assistive-technology use considered?

A visually attractive screen that does not support the real workflow is a failure. A functional screen that is confusing or inconsistent is also a failure.

---

# 11. PHASE 5 — IMPLEMENTATION

Implementation is allowed only after discovery, business scope, information architecture, design system and required screen specifications have passed their approval gates.

## 11.1 Implementation principles

- Follow the actual repository architecture.
- Reuse verified, sound application services and API contracts.
- Keep presentation logic separate from business rules.
- Use real application data and supported APIs.
- Respect authorization and data scope.
- Preserve approved offline/PWA behavior.
- Use generated API types correctly.
- Keep components cohesive and maintainable.
- Avoid unnecessary abstractions and dependencies.

Never:

- Create fake buttons or non-functional navigation.
- Hardcode sample data as if it were production data.
- Duplicate accounting rules in the frontend.
- Bypass backend validation or authorization.
- Modify database schema merely to simplify presentation.
- Manually edit generated API types.
- Remove existing tests.
- Add unapproved business functionality.

## 11.2 Controlled implementation sequence

Adjust based on verified dependencies and approved scope:

1. Application shell and navigation.
2. Design tokens and shared components.
3. Company setup and administration.
4. Master data.
5. Chart of Accounts.
6. Opening balances.
7. General Ledger and journal transactions.
8. Sales and receivables.
9. Purchasing and payables.
10. Cash and bank.
11. Inventory.
12. Tax and electronic invoices.
13. Financial reports.
14. Audit, monitoring and system operations.

Implement in vertical slices. Each slice includes:

- Approved screen specification.
- UI implementation.
- Real data/API integration.
- Permission enforcement.
- Validation and error handling.
- Component and workflow tests.
- Regression checks.
- Code review.
- Updated documentation.

## 11.3 Definition of a functional screen

A screen is not complete merely because it renders.

It is complete only when:

- Its business purpose is correct.
- Its information hierarchy is approved.
- Its data is real and correctly sourced.
- Its actions work.
- Its validations work.
- Its permissions are enforced.
- Its workflow transitions are correct.
- Its loading, empty, error and success states work.
- Its navigation works.
- Its audit behavior is correct where required.
- Its tests pass.
- Its documentation is current.

---

# 12. PHASE 6 — QUALITY ASSURANCE AND RECONCILIATION

## 12.1 UI and interaction testing

Test:

- Rendering.
- Navigation.
- Forms and validation.
- Tables and filters.
- Search, sorting and pagination.
- Dialogs and confirmations.
- Keyboard interactions.
- Responsive behavior.
- Accessibility.
- Loading, empty, error and success states.
- Permission-dependent rendering.

## 12.2 Business testing

Test valid and invalid scenarios:

- Valid transactions.
- Missing required data.
- Duplicate transactions.
- Inactive master data.
- Closed accounting periods.
- Unbalanced journals.
- Unauthorized operations.
- Approval and rejection.
- Posting and reversal.
- Reconciliation.
- Import/export failures.
- Offline and synchronization behavior where supported.

## 12.3 Data integrity

Verify:

- UI values match authoritative backend values.
- Financial totals are correct.
- Debit and credit reconcile.
- Reports reconcile with source transactions.
- Display formatting does not change underlying values.
- No unauthorized data is exposed.
- No local-only transaction is represented as server-confirmed.
- No duplicate posting occurs through retry or synchronization.

## 12.4 Regression and build verification

Discover and use the repository's actual commands for:

- Build.
- Type checking.
- Linting.
- Unit tests.
- Component tests.
- Integration tests.
- Browser tests, if available.

Record exact commands, environment, results and failures. Do not claim tests passed unless they were actually executed.

Do not weaken or bypass tests to achieve a green result.

---

# 13. GOVERNANCE DOCUMENTATION AND SOURCE OF TRUTH

Use the existing documentation conventions if suitable. Do not create a duplicate documentation system.

If no suitable structure exists, propose:

```text
docs/uiux/
  00-governance/
    PROJECT_CONTEXT.md
    EXECUTION_RULES.md
    DECISION_LOG.md
    ASSUMPTION_REGISTER.md
    OPEN_QUESTIONS.md
    RISK_REGISTER.md
    CHANGE_LOG.md

  01-discovery/
    REPOSITORY_ASSESSMENT.md
    CURRENT_STATE.md
    MODULE_INVENTORY.md
    EXISTING_SCREEN_INVENTORY.md
    COMPONENT_INVENTORY.md
    API_CONTRACT_ASSESSMENT.md
    DATA_MODEL_ASSESSMENT.md
    WORKFLOW_INVENTORY.md
    ROLE_PERMISSION_MATRIX.md
    GAP_ANALYSIS.md

  02-business-analysis/
    BUSINESS_REQUIREMENTS.md
    BUSINESS_RULES.md
    ACCOUNTING_RULES.md
    PERSONAS.md
    USER_JOURNEYS.md
    PROCESS_FLOWS.md

  03-information-architecture/
    NAVIGATION_MAP.md
    SCREEN_REGISTRY.md
    SCREEN_SPECIFICATIONS.md
    TRACEABILITY_MATRIX.md

  04-design-system/
    DESIGN_PRINCIPLES.md
    DESIGN_TOKENS.md
    COMPONENT_CATALOG.md
    INTERACTION_PATTERNS.md
    FORMATTING_STANDARDS.md

  05-implementation/
    IMPLEMENTATION_PLAN.md
    IMPLEMENTATION_STATUS.md
    COMPONENT_MAPPING.md
    LEGACY_RETIREMENT_MAP.md

  06-quality/
    UI_TEST_PLAN.md
    BUSINESS_TEST_PLAN.md
    ACCESSIBILITY_CHECKLIST.md
    REGRESSION_REPORT.md
    ACCEPTANCE_REPORT.md
```

Adapt this structure to the repository. Create only documents that are needed and maintain them as the actual source of truth.

## 13.1 Requirement Traceability Matrix

Every approved requirement must map through:

`Requirement → Business Rule → User Journey → Screen → Component → API/Use Case → Data Entity → Test Case`

Record explicit exceptions where a link is not applicable.

## 13.2 Screen Coverage Matrix

Every approved in-scope capability must map to an appropriate screen or a documented decision that no dedicated screen is needed.

## 13.3 Assumption Register

Record:

- Assumption ID.
- Description.
- Why it is needed.
- Evidence/source.
- Impact if wrong.
- Owner.
- Status.
- Resolution.

## 13.4 Decision Log

Record:

- Decision ID.
- Date.
- Context.
- Options considered.
- Decision.
- Rationale.
- Impacted requirements/screens/components.
- Approval status.

## 13.5 Risk Register

Track:

- Accounting risks.
- Data integrity risks.
- Security/privacy risks.
- Regulatory risks.
- UX/usability risks.
- Technical risks.
- Offline/synchronization risks.
- Delivery and migration risks.

## 13.6 Change control

For every material change record:

- What changed.
- Why.
- Evidence.
- Affected requirements.
- Affected screens.
- Affected APIs/data.
- Affected tests.
- Risk.
- Approval status.

## 13.7 Progress dashboard

Track counts and status for:

- Modules discovered.
- Requirements validated.
- Open questions.
- Screens inventoried.
- Screens approved.
- Screens specified.
- Screens implemented.
- Screens tested.
- Legacy screens retired.
- Critical defects.
- Accepted deliverables.

Never report completion based only on files created or pages rendered.

---

# 14. APPROVAL GATES

The agent must not silently move through all phases.

| Gate | Required evidence | Approval needed |
|---|---|---|
| G0 — Discovery baseline | Repository and current-state report | Yes |
| G1 — Business baseline | Scope, requirements, rules, personas, unknowns | Yes |
| G2 — Information architecture | Navigation, journeys, screen registry | Yes |
| G3 — Design system | Tokens, components, Golden Screens | Yes |
| G4 — Screen specifications | Complete approved in-scope screen specs | Yes |
| G5 — Implementation slices | Working screens, tests, review evidence | Per agreed milestone |
| G6 — Legacy retirement | Replacement verified, dependencies mapped, rollback plan | Yes |
| G7 — Final acceptance | Coverage, reconciliation, test and risk reports | Yes |

Do not interpret silence as approval. If approval is not available, stop at the gate and present the evidence and decision required.

---

# 15. STOP CONDITIONS AND ESCALATION

Stop and ask for clarification when:

- Business requirements contradict each other.
- Accounting treatment is unclear.
- Data ownership or source of truth is ambiguous.
- Critical authorization rules are missing.
- The actual architecture conflicts with the requested change.
- Regulatory applicability cannot be verified.
- A proposed change may damage data or existing functionality.
- Offline synchronization semantics could cause duplicate or inconsistent financial records.
- An API contract cannot support the required behavior.
- A legacy component has hidden business behavior that has not been mapped.

Do not ask the user questions that can be answered by inspecting the repository.

Batch related questions and prioritize questions that materially affect correctness, risk, scope or architecture.

Do not stop for minor cosmetic decisions that can safely follow approved design conventions.

---

# 16. LEGACY UI RETIREMENT GATE

A legacy screen/component may be retired only when all applicable conditions are met:

- Its business purpose is documented.
- Its routes and dependencies are mapped.
- Its event handlers and embedded logic are understood.
- Its replacement is implemented.
- Replacement behavior is verified.
- Its data behavior is reconciled.
- Its permissions are verified.
- Relevant tests pass.
- Integrations and navigation are migrated.
- Rollback/recovery is practical.
- Retirement is recorded in the change log.

Do not delete a legacy UI element solely because it looks poor. Replace it with verified equivalent or improved business behavior.

---

# 17. FINAL ACCEPTANCE CRITERIA

The project can be declared complete only when:

1. All in-scope modules have been discovered and classified.
2. All existing screens and relevant components have been inventoried.
3. Approved business requirements have traceability.
4. All approved screens have complete specifications.
5. A consistent and implemented design system exists.
6. All approved in-scope views have been implemented.
7. All implemented actions are functional.
8. Real API/backend integration is verified.
9. Authentication and authorization are respected.
10. Accounting controls and financial data integrity are verified.
11. Loading, empty, error, success, disabled and permission states are handled as applicable.
12. Offline/PWA behavior is accurate and safe where applicable.
13. Accessibility and usability checks are completed.
14. Automated tests pass, or approved exceptions are documented.
15. Regression testing is completed.
16. Legacy UI retirement is controlled and documented.
17. Documentation reflects the actual implementation.
18. No unresolved critical accounting, security, data-integrity or business risks remain.

Targets:

- 100% coverage of the **approved in-scope Screen Registry**.
- 100% traceability of approved critical requirements.
- 100% verification of critical accounting controls and authorization scenarios.
- Zero unresolved critical defects at final acceptance.

These targets do not authorize inventing scope or claiming untested coverage.

---

# 18. FIRST EXECUTION — EXACT INSTRUCTIONS

For the first execution, do **Phase 0 only**.

The agent must:

1. Read this entire document.
2. Confirm the current working directory is the `accounting` project root.
3. Read repository-specific agent instructions.
4. Inspect Git status and preserve user changes.
5. Discover actual frontend and backend architecture.
6. Verify the supplied frontend stack against package manifests and configuration.
7. Inventory existing modules, screens, components, APIs and workflows.
8. Assess current UI quality and technical dependencies.
9. Identify business behavior embedded in legacy presentation code.
10. Produce the Phase 0 discovery report and prioritized approval questions.

The first execution must NOT:

- Implement or redesign UI.
- Delete or rename legacy files.
- Modify database schema or migrations.
- Modify business logic.
- Modify API contracts.
- Modify generated types.
- Install, remove, upgrade or downgrade dependencies.
- Change PWA, IndexedDB or WebCrypto behavior.
- Refactor source code.
- Modify tests or configuration.
- Create a new frontend application.
- Begin Phase 1 or later without approval.

The first deliverable must contain:

1. Executive Summary.
2. Verified Technology and Architecture.
3. Repository Structure.
4. Existing Module Inventory.
5. Existing Screen Inventory.
6. Existing Component Inventory.
7. API and Data Contract Assessment.
8. Domain and Workflow Assessment.
9. Authentication and Authorization Assessment.
10. PWA/Offline/Security Assessment.
11. Existing UI/UX Quality Assessment.
12. Legacy UI Dependency and Retirement Risks.
13. Test and Build Baseline.
14. Gaps, Conflicts and Unknowns.
15. Prioritized Product Owner Questions.
16. Recommended Next Phase and Approval Decisions.

Every material finding must be supported by repository evidence.

End with a clear statement:

- What is verified.
- What is inferred.
- What remains unknown.
- What must be decided by the product owner.
- What the agent recommends doing next.

**Do not make changes in the first execution. Discovery before design. Evidence before assumptions. Approval before implementation.**

---

# 19. OPERATING PRINCIPLES

Keep these principles visible throughout the project:

1. Discover before designing.
2. Understand the business before drawing screens.
3. Preserve business value, not visual mistakes.
4. Design from workflows, not database tables.
5. Use evidence, not assumptions.
6. Prefer clear and simple over clever and complicated.
7. Design for exceptions, not only happy paths.
8. Treat financial data integrity as critical.
9. Distinguish local/offline state from server-confirmed state.
10. Make every important requirement traceable and testable.
11. Replace legacy UI only through controlled migration.
12. Never declare completion without verification.

**Final mission: Build a professional, coherent, business-accurate ERP accounting experience—not a collection of attractive but disconnected screens.**
