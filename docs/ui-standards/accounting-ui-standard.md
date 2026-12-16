# ACCOUNTING WEBAPP UI STANDARD
## Vietnamese Accounting Service Provider — Production Edition

**Document ID:** ACCOUNTING-UI-STD-001  
**Version:** 2.0  
**Status:** Proposed Standard — Subject to Repository Discovery, Accounting Validation and Security Review  
**Product Model:** Accounting Service Provider — One Employee Serves Multiple Client Companies — One Dedicated Database per Client Company

---

# 1. Purpose and Scope

This standard governs the UI/UX design and behavior of an accounting web application operated by a Vietnamese accounting service provider.

The platform is designed around the following business model:

- One accounting service provider serves many client companies.
- One employee may be assigned to multiple client companies.
- One client company may be served by multiple employees.
- Each client company has one dedicated accounting database.
- Each client company has its own accounting regime, accounting policies, fiscal year, chart of accounts, tax configuration, accounting periods and business data.
- Accounting employees advise and perform accounting operations for their assigned clients.
- Client-specific accounting decisions must be traceable and follow the client's authorization process.

This is not a conventional multi-company ERP where all companies are simply branches or entities inside one shared accounting workspace.

The platform must support two distinct responsibilities:

1. Operating the accounting service organization.
2. Performing accounting services inside each authorized client company.

**Core principle: Make switching between clients easy. Make crossing client boundaries impossible without explicit authorization.**

# 2. Governing Principles

All UI decisions must follow these principles:

1. **Do Not Reinvent the Wheel:** Reuse proven components, established patterns and existing project capabilities.
2. **Always Verify:** Do not assume business rules, accounting correctness, permissions or technical behavior without evidence.
3. **Divide and Conquer:** Separate service-provider operations, client accounting operations and platform administration.
4. **Do Not Overengineer:** Implement the simplest design that meets production requirements.
5. **Employee-Centric Operations:** Organize service work around employees, assignments, tasks, deadlines and reviews.
6. **Client-Specific Accounting:** Every client has independent accounting configurations and records.
7. **Database Isolation:** A client must never access another client's database without explicit authorization.
8. **Accounting Correctness:** Financial data must be accurate, consistent, explainable and traceable.
9. **Prevent Errors:** Prefer validation and preventive controls over correcting mistakes after posting.
10. **Preserve Evidence:** Important accounting and administrative actions must be auditable.

# 3. Product Information Architecture

The product must provide two distinct workspaces.

## 3.1 Service Provider Workspace

Purpose: Manage the accounting service organization and its service operations.

Suggested navigation:

- My Workspace
- Client Management
- Client Assignments
- Team Management
- Work Management
- Review & Quality Control
- Deadlines & Compliance
- Service Reports
- Organization Administration

## 3.2 Client Accounting Workspace

Purpose: Perform accounting operations for one selected client.

Suggested navigation:

- Company Profile
- Accounting Configuration
- Master Data
- Purchasing
- Sales
- Inventory
- Cash & Bank
- Receivables & Payables
- Accounting Vouchers
- General Ledger
- Tax & E-Invoices
- Accounting Books
- Financial Reports
- Accounting Periods
- Documents & Audit Trail

The client workspace must clearly display the active company context.

## 3.3 Platform Administration

Infrastructure administration must be separated from normal accounting operations.

Examples:

- User and organization administration.
- Client database registry.
- Database health and migration status.
- Backup and recovery operations.
- Platform configuration.

Organization administration must not automatically grant access to client financial data.

# 4. Employee-Centric Experience

The employee workspace should answer:

- Which clients am I responsible for?
- What work is pending?
- Which accounting periods need attention?
- Which deadlines are approaching?
- Which clients have incomplete records?
- Which tasks are overdue or blocked?
- Which items require review or approval?
- Which client databases are unavailable?

## 4.1 My Assigned Clients

Display:

- Client name.
- Tax identification number (MST).
- Service status.
- Assigned role and responsibility.
- Accounting period.
- Pending tasks.
- Upcoming deadlines.
- Last activity.
- Database availability.

## 4.2 Workload Management

Workload must consider more than the number of assigned clients.

Relevant factors include:

- Transaction volume.
- Number of vouchers and documents.
- Business complexity.
- Inventory and warehouse complexity.
- Number of accounting periods requiring attention.
- Tax and reporting deadlines.
- Outstanding reconciliation work.
- Review and approval workload.

Do not assume that two employees with the same number of clients have equivalent workloads.

## 4.3 Absence and Handover

Support:

- Primary accountant.
- Secondary accountant.
- Substitute accountant.
- Reviewer.
- Approver.
- Assignment history.
- Handover status and outstanding work.

# 5. Client Directory and Lifecycle

Each client record should contain:

- Legal company name.
- Trading name.
- Tax identification number.
- Enterprise registration information.
- Address and contact information.
- Legal representative.
- Business sector.
- Business model.
- Company size classification.
- Accounting service scope.
- Fiscal year.
- Accounting regime.
- Assigned employees.
- Service status.

## 5.1 Client Lifecycle

Suggested states:

- Prospect
- Onboarding
- Active
- Temporarily Suspended
- Termination Pending
- Terminated

## 5.2 Client Onboarding

Recommended workflow:

1. Create client profile.
2. Verify legal and tax information.
3. Define service scope.
4. Assess business characteristics and accounting requirements.
5. Assess accounting regime eligibility.
6. Assign responsible employees.
7. Configure client-specific roles.
8. Provision dedicated database.
9. Verify database connectivity and schema.
10. Configure fiscal year, accounting regime and accounting policies.
11. Configure chart of accounts and opening balances.
12. Validate initial data.
13. Activate client workspace.

Terminating a service relationship must not automatically delete the client's database or accounting evidence.

# 6. Client Assignment and Authorization

The system must support a many-to-many relationship between employees and client companies.

One employee can serve multiple clients. One client can have multiple assigned employees.

Organization membership and client assignment are separate concepts.

## 6.1 Client-Specific Roles

Examples:

- Primary Accountant
- General Accountant
- Cashier
- Inventory Accountant
- Tax Accountant
- Reviewer
- Chief Accountant
- Client Approver
- Read-only Auditor

Roles must be configurable according to actual business requirements.

## 6.2 Permission Categories

Permissions should distinguish:

- View
- Create
- Edit
- Submit
- Review
- Approve
- Post
- Reverse
- Export
- Close Period
- Reopen Period
- Manage Master Data
- Manage Accounting Configuration

## 6.3 Assignment Audit

Record:

- Employee.
- Client.
- Role.
- Responsibility.
- Effective date.
- Expiry date, where applicable.
- Reason for assignment.
- Authorizer.
- Assignment history.

Revoked assignments must no longer grant access to future requests.

# 7. Accounting Regime Management — Client-Specific

**This is a core business rule of the platform.**

Each client company must have its own accounting regime profile. Different clients served by the same accounting employee may use different accounting regimes.

The platform must not impose one global accounting regime on all clients.

## 7.1 Fundamental Rules

1. One client company has one active accounting regime for a given applicable accounting period, subject to legal requirements and permitted transition arrangements.
2. Different client companies may use different accounting regimes.
3. Accounting regime selection is client-specific, not employee-specific or organization-wide.
4. A client must not automatically inherit the accounting regime of another client.
5. The system must preserve the regime and configuration applicable to historical accounting periods.
6. Regime changes must follow applicable legal requirements, effective dates and consistency rules.

## 7.2 Distinguish Three Different Factors

The UI and data model must not confuse these concepts:

**A. Business Size — Quy mô doanh nghiệp**

Examples of assessment factors:

- Revenue.
- Total assets.
- Number of employees.
- Business sector.
- Other applicable legal classification criteria.

Business size must be assessed according to the applicable legal definitions, not merely the client's self-description.

**B. Transaction Volume — Khối lượng giao dịch**

Examples:

- Number of purchase invoices.
- Number of sales invoices.
- Number of accounting vouchers.
- Number of journal entries.
- Number of inventory movements.
- Number of bank transactions.
- Number of warehouses and business locations.
- Number of monthly accounting documents.

Transaction volume is used to assess workload, operational complexity, service capacity and appropriate accounting processes.

Transaction volume alone does not determine legal eligibility for an accounting regime.

**C. Accounting Regime — Chế độ kế toán**

Examples may include applicable Vietnamese accounting regimes such as:

- Circular 99/2025/TT-BTC.
- Circular 133/2016/TT-BTC, where eligible and applicable.
- Circular 58/2026/TT-BTC, where eligible and applicable.
- Other applicable specialized accounting regimes, if relevant.

The system must maintain a versioned regime catalog and must not assume that every client is eligible for every regime.

## 7.3 Regime Assessment and Recommendation Workflow

The system should support this workflow:

1. Collect the client's legal and business information.
2. Assess the client's legal classification and eligibility.
3. Assess business size and operating characteristics.
4. Assess transaction volume and operational complexity.
5. Identify legally available accounting regime options.
6. Allow the assigned accountant to prepare a recommendation.
7. Record the rationale and supporting evidence.
8. Submit the recommendation for the required client-side decision or approval.
9. Record the authorized decision.
10. Configure the approved regime.
11. Validate the configuration before activation.
12. Preserve the decision history.

The assigned accountant is responsible for professional assessment and advice within their authority. The employee must not unilaterally make a legally significant client decision without the required authorization.

## 7.4 Regime Profile UI

Each client should have a dedicated Accounting Regime Profile containing:

- Current accounting regime.
- Applicable legal basis.
- Eligibility status.
- Business size classification.
- Business sector.
- Fiscal year.
- Effective date.
- Assessment date.
- Transaction volume assessment.
- Operational complexity assessment.
- Accountant recommendation.
- Recommendation rationale.
- Supporting documents.
- Client decision or approval.
- Authorized decision-maker.
- Approval date.
- Regime change history.

The UI should distinguish:

- Not assessed.
- Assessment in progress.
- Eligible.
- Ineligible.
- Recommendation pending.
- Client confirmation pending.
- Approved.
- Active.
- Change pending.
- Superseded.

## 7.5 Regime Changes

A regime change must not be treated as a simple dropdown update.

Before activation, the system must validate:

- Legal eligibility.
- Effective date.
- Applicable financial year.
- Accounting consistency.
- Chart of accounts impact.
- Opening balance and comparative data impact.
- Reporting impact.
- Required transition procedures.
- Approval and evidence.

The system must not automatically change every client to a new regime merely because a new regulation takes effect.

## 7.6 Separate Accounting Regime from Tax Configuration

Accounting regime and tax configuration are related but distinct.

A client may have separate configurations for:

- Accounting regime.
- Tax declaration obligations.
- VAT treatment.
- Invoice requirements.
- Tax calculation policies.
- Tax reporting periods.
- Other applicable tax obligations.

Do not combine these into one generic setting named "Accounting Mode".

# 8. Database-per-Client Architecture Reflected in UI

Each client company has one dedicated accounting database.

The user interacts with a client company, not a database connection string.

## 8.1 Database Registry

For privileged administrators only, display:

- Client.
- Safe database alias.
- Database lifecycle status.
- Connection health.
- Schema version.
- Migration status.
- Backup status.
- Last successful health check.

Never display passwords, secrets or raw connection strings.

## 8.2 Database Status

Suggested statuses:

- Provisioning
- Available
- Degraded
- Unavailable
- Migration Required
- Maintenance
- Read-only
- Recovery in Progress
- Archived

## 8.3 Database Context Rules

- Resolve database routing on the server.
- Never trust arbitrary database identifiers supplied by the browser.
- Validate the selected client against authenticated user assignments.
- Never silently switch to another client's database.
- Preserve recoverable user input after connection failures.
- Prevent duplicate submissions during retries.
- Log database routing and privileged operations.
- Restrict cross-client access to explicitly authorized operational workflows.

## 8.4 Database Failure UX

When a client database is unavailable:

- Identify the affected client.
- Explain the actual operational impact.
- Preserve recoverable input.
- Prevent accidental duplicate posting.
- Provide safe retry behavior.
- Do not imply that data was saved if the operation failed or its outcome is unknown.

# 9. Client Workspace Context

Every client accounting screen must make the active client clear.

Persistent context should include:

- Client name.
- MST.
- Client status.
- Current employee role.
- Accounting period.
- Accounting regime, where relevant.
- Read-only or restricted state, where applicable.

## 9.1 Client Switching

When switching clients:

- Detect unsaved changes.
- Prevent stale forms from being submitted under the new client.
- Clear client-specific cached data.
- Reset client-specific filters.
- Reload permissions.
- Reload accounting configuration.
- Reload the active accounting period.
- Confirm that the selected client database is available.

Breadcrumb example:

Service Provider → Client Company → Accounting → General Ledger

# 10. Vietnamese Accounting and Regulatory Context

Each client must have its own regulatory and accounting configuration.

The platform must support:

- Applicable accounting regime.
- Effective date.
- Fiscal year.
- Accounting periods.
- Chart of accounts.
- Accounting policies.
- Financial statement configuration.
- Tax configuration.
- Invoice configuration.
- Reporting requirements.

Regulatory changes must be versioned by effective date.

For example, the application must account for the effective-date and financial-year application rules of Circular 99/2025/TT-BTC. Do not blindly switch all clients on 01/01/2026 without evaluating the applicable financial year and transition requirements.

The system must distinguish:

1. Legal requirements.
2. Client-approved accounting policies.
3. Internal service-provider procedures.
4. Product-specific technical conventions.

Regulatory rules must be validated against authoritative Vietnamese legal sources before implementation.

# 11. Vietnamese Localization

Default locale:

- Language: Vietnamese (`vi-VN`)
- Timezone: `Asia/Ho_Chi_Minh`
- Date: `dd/MM/yyyy`
- Date and time: `dd/MM/yyyy HH:mm`
- Accounting period: `MM/yyyy`
- Number: `1.234.567,89`
- VND: `25.000.000`
- Percentage: `10,5%`

The UI must distinguish:

- Document date.
- Invoice date.
- Accounting date.
- Payment date.
- System creation time.
- Approval time.
- Posting time.

Financial calculations must use decimal-safe representations. Do not use binary floating-point for authoritative monetary calculations.

Rounding rules must be explicit and consistent with applicable accounting and tax requirements.

# 12. Accounting Master Data

Master data belongs to the selected client database unless a specific shared reference-data requirement is approved.

Examples:

- Chart of Accounts.
- Customers.
- Suppliers.
- Employees.
- Items.
- Item Categories.
- Warehouses.
- Units of Measure.
- Tax Codes.
- Payment Methods.
- Cost Centers.
- Accounting Dimensions.

## 12.1 Chart of Accounts

Display relevant attributes:

- Account code.
- Account name.
- Parent account.
- Hierarchy level.
- Account nature.
- Posting permission.
- Analytical dimensions.
- Active/inactive status.
- Applicable regime version.

Do not assume one universal chart of accounts for every client.

# 13. Accounting Voucher UI

Voucher forms must be designed according to the actual voucher type and accounting workflow.

Support:

- Voucher number.
- Document date.
- Accounting date.
- Related invoice.
- Counterparty.
- Description.
- Debit and credit lines.
- Attachments.
- Supporting evidence.
- Preparation and review information.

## 13.1 Validation

Validate:

- Required fields.
- Account validity.
- Debit/credit balance.
- Accounting period status.
- Duplicate voucher conditions.
- Related document references.
- Client-specific accounting policies.
- Posting permissions.

## 13.2 Voucher Lifecycle

Suggested states:

- Draft
- Submitted
- Under Review
- Approved
- Rejected
- Posted
- Reversed
- Cancelled

Approval and posting are separate actions.

Posted accounting entries must not be directly edited or deleted. Corrections must follow an authorized and auditable process.

# 14. E-Invoice and Tax UI

The UI should display:

- Invoice number and series.
- Invoice date.
- Seller and buyer information.
- Tax identification numbers.
- Goods or service details.
- Tax rates.
- Taxable amounts.
- Tax amounts.
- Total amount.
- XML and rendered invoice.
- Tax authority reference or response.
- Invoice status.
- Linked voucher.
- Adjustment or replacement history.

Distinguish invoice lifecycle states and integration states.

Do not treat a successful API request as proof that the tax authority has accepted an invoice.

Tax rules must be versioned and validated against applicable regulations.

# 15. Accounting Books and Financial Reports

Support applicable reports and accounting books, including:

- General Journal.
- General Ledger.
- Cash Books.
- Bank Books.
- Customer Subledgers.
- Supplier Subledgers.
- Inventory Books.
- Trial Balance.
- Financial Statements.
- Other required reports.

Every report must clearly identify:

- Client name.
- MST.
- Accounting regime.
- Reporting period.
- Date range.
- Currency and unit.
- Generation time.
- Generated by.

## 15.1 Reconciliation

Support reconciliation between:

- General Ledger and subledgers.
- Inventory and inventory accounting.
- Receivables and customer balances.
- Payables and supplier balances.
- Cash/bank and accounting balances.
- Tax data and accounting data.

Cross-client financial reporting must not be enabled by default. Any cross-client financial aggregation requires explicit authorization, purpose, provenance and appropriate controls.

# 16. Accounting Period and Closing

Each client has its own fiscal year and accounting periods.

Period management must support:

- Period status.
- Opening and closing dates.
- Period locks.
- Closing checklist.
- Outstanding work.
- Approval status.
- Reopening history.

## 16.1 Closing Checklist

Examples:

- Unposted vouchers.
- Pending approvals.
- Bank reconciliation.
- Receivables reconciliation.
- Payables reconciliation.
- Inventory reconciliation.
- Missing documents.
- Tax reconciliation.
- Abnormal balances.
- Required reports.

Distinguish mandatory blocking conditions from warnings.

Reopening a closed period requires appropriate permission, reason and audit history.

# 17. Trading and Wholesale Accounting Operations

The product should support accounting workflows relevant to Vietnamese trading and wholesale businesses.

Examples:

- Purchasing.
- Sales.
- Inventory.
- Receivables.
- Payables.
- Cash and bank.
- Goods receipt.
- Goods delivery.
- Invoicing.
- Payments.
- Inventory valuation.

The UI should preserve relationships between business documents and accounting records.

Users should be able to trace:

Business Transaction → Supporting Document → Invoice → Accounting Voucher → General Ledger

Inventory screens should distinguish quantity, cost, inventory value and movement history.

# 18. Accounting Service Provider Operations

Service operations must be managed independently from client accounting transactions.

## 18.1 Task Management

Task attributes:

- Client.
- Accounting period.
- Task type.
- Assigned employee.
- Reviewer.
- Due date.
- Priority.
- Status.
- Evidence.
- Completion time.

## 18.2 Deadline Management

Support views by:

- Employee.
- Client.
- Team.
- Task.
- Accounting period.

Distinguish:

- Upcoming.
- Due today.
- Overdue.
- Completed.
- Blocked.

Regulatory deadlines must be versioned and validated, not hardcoded without evidence.

## 18.3 Review and Quality Control

Support:

- Review assignment.
- Review checklist.
- Findings.
- Required corrections.
- Resubmission.
- Reviewer comments.
- Resolution evidence.
- Review history.

Task completion is not equivalent to formal accounting period closure.

## 18.4 Client Communication

Record relevant service communications, requests, document reminders and decisions.

Important accounting instructions and regime decisions should be linked to the corresponding client and effective period.

# 19. Administration and Database Operations

Separate administration into:

1. Organization administration.
2. Client administration.
3. Accounting administration.
4. Infrastructure administration.

Infrastructure administration should be restricted to authorized personnel.

## 19.1 Backup and Recovery

Display:

- Last backup.
- Backup status.
- Backup retention.
- Recovery point.
- Recovery test status.
- Restore eligibility.

A successful backup does not prove that data can be recovered.

Restore operations require preview, authorization, execution plan and audit history.

# 20. Security, Tenant Isolation and Privacy

Effective authorization must consider:

- Authenticated employee.
- Organization membership.
- Client assignment.
- Client-specific role.
- Resource permissions.
- Client lifecycle status.
- Session status.
- Relevant approval authority.

Isolation must cover:

- Database connections.
- APIs.
- Background jobs.
- Attachments.
- Exports.
- Search.
- Caches.
- Notifications.
- Audit records.
- Logs.

The backend must resolve the client database using trusted server-side context.

Revoked permissions must affect subsequent requests and invalidate relevant cached authorization data.

Protect tax identifiers, personal information, bank details, financial information and credentials.

# 21. Visual Design System

Use a restrained, professional enterprise interface.

Design priorities:

- Readability.
- Consistency.
- Data density appropriate to accounting work.
- Clear hierarchy.
- Fast navigation.
- Visible client context.
- Accessible interaction.

Use semantic colors consistently.

Never communicate a critical status through color alone. Always provide a readable text label or equivalent accessible indication.

Use centralized design tokens for typography, spacing, colors, borders, elevation and component states.

# 22. Form and Data-entry Rules

Every form must have:

- Clear purpose.
- Explicit labels.
- Required-field indicators.
- Logical grouping.
- Appropriate defaults.
- Inline validation.
- Clear error messages.
- Safe submit behavior.
- Unsaved-change protection.

Validation must distinguish:

- Field validation.
- Accounting rule validation.
- Period validation.
- Permission errors.
- Duplicate detection.
- Database errors.
- Integration errors.

Frontend validation must never replace backend validation.

Preserve recoverable user input when an operation fails.

# 23. Table and Financial Data Display

Tables must support appropriate:

- Search.
- Filtering.
- Sorting.
- Pagination.
- Column alignment.
- Export permissions.
- Empty states.
- Loading states.
- Error states.

Display conventions:

- Text: left aligned.
- Numeric values: right aligned.
- Dates: localized.
- Codes: preserve exact formatting.
- Totals: visually distinguishable.

Clearly distinguish:

- Debit and credit.
- Quantity and amount.
- Opening balance, movement and closing balance.
- Original currency and converted currency.
- Page totals and full-result totals.

Do not hide important accounting context in tooltips alone.

# 24. Error Handling and Production Reliability

The UI must communicate the actual result of an operation.

Distinguish:

- Saved.
- Submitted.
- Approved.
- Posted.
- Reversed.
- Export generated.
- Database unavailable.
- Integration accepted.
- Integration rejected.
- Integration pending.
- Outcome unknown.

Handle:

- Network interruption.
- API failure.
- Session expiration.
- Concurrent edits.
- Duplicate submissions.
- Database failure.
- Background job failure.
- File upload/download failure.
- External integration failure.

Retries must be safe and idempotent where applicable.

Technical telemetry and accounting audit trails are separate concerns.

# 25. Responsive Design and Accessibility

Desktop is the primary environment for:

- Accounting data entry.
- General Ledger.
- Reconciliation.
- Financial reports.
- Bulk operations.

Tablet is suitable for:

- Review.
- Approval.
- Dashboard.
- Lookup.

Mobile is suitable for:

- Notifications.
- Task status.
- Deadlines.
- Dashboard.
- Simple approvals.

Do not force complex accounting forms onto mobile layouts when doing so compromises accuracy.

Support keyboard navigation, visible focus, adequate contrast and semantic labels.

# 26. Frontend Engineering Standards

Before modifying the frontend:

1. Inspect the actual repository.
2. Identify the real frontend framework and version.
3. Inventory existing components and routes.
4. Identify existing design tokens and UI conventions.
5. Inspect API contracts and generated types.
6. Identify current tests.
7. Reuse existing architecture where appropriate.

Known previous frontend direction includes Svelte 5, TypeScript, Vite, Tailwind CSS, generated API types and Vitest. These are reference context only; verify the current repository before making assumptions.

Engineering requirements:

- Reuse existing components.
- Use typed API contracts.
- Keep financial calculations authoritative on the backend.
- Keep client context explicit and validated.
- Avoid duplicated business rules in the frontend.
- Avoid new dependencies without evidence.
- Test client switching.
- Test assignment revocation.
- Test permission boundaries.
- Test database failures.
- Test duplicate submissions.
- Test locale and financial precision.
- Test cross-client isolation.
- Test file and export isolation.
- Test regime selection and effective-date behavior.

# 27. UI Component Catalog

Recommended reusable components:

- EmployeeWorkspaceHeader
- ClientSwitcher
- ClientContextHeader
- ClientAssignmentBadge
- ClientStatusBadge
- DatabaseStatusIndicator
- WorkloadSummary
- TaskList
- DeadlineIndicator
- AccountingPeriodSelector
- AccountingRegimeBadge
- AccountingRegimeProfile
- RegimeAssessmentPanel
- RegimeRecommendationPanel
- RegimeChangeHistory
- CurrencyInput
- NumberInput
- DatePicker
- DataTable
- AccountingTable
- StatusBadge
- ConfirmDialog
- FileUploader
- AttachmentList
- AuditTimeline
- ReconciliationPanel
- ErrorState
- EmptyState

These are logical component responsibilities, not a requirement to create all components immediately.

Reuse existing components whenever they already meet the requirements.

# 28. UI Quality Gates

Every GUI object must be reviewed against the following dimensions:

## 28.1 Service Provider Context

- Does the screen support the correct service-provider workflow?
- Does it identify employee responsibilities?
- Does it distinguish organization-level and client-level operations?

## 28.2 Client Context

- Is the active client clear?
- Is the correct accounting period selected?
- Is the client's accounting regime clear where relevant?

## 28.3 Security and Isolation

- Is access limited to assigned clients?
- Are permissions enforced by the backend?
- Is database routing isolated?
- Can stale client data leak after switching?

## 28.4 Accounting Correctness

- Are accounting dates and document dates distinguished?
- Are debit and credit handled correctly?
- Are accounting periods respected?
- Are regime-specific rules respected?
- Is every important action traceable?

## 28.5 Regime Governance

- Is regime selection based on legal eligibility?
- Is business size distinguished from transaction volume?
- Is the employee recommendation recorded?
- Is the client's authorized decision recorded?
- Are effective dates and transition requirements respected?

## 28.6 Usability and Reliability

- Is the screen understandable to its intended role?
- Are errors actionable?
- Are loading, empty and failure states implemented?
- Is data preserved safely?

# 29. Production Acceptance Gates

A GUI feature must not be considered production-ready merely because it looks correct.

No-Go conditions include:

- Unauthorized client access.
- Incorrect database routing.
- Cross-client data leakage.
- Unauthorized accounting posting.
- Incorrect accounting calculations.
- Untraceable posted records.
- Incorrect financial reports.
- Posting into a closed period without authorization.
- Loss or duplication of accounting data.
- Missing critical supporting evidence.
- Uncontrolled privileged operations.
- Invalid accounting regime selection.
- Regime changes without required authorization or transition controls.
- Material noncompliance with applicable regulations.

Conditional Go requires documented limitations, compensating controls, responsible owners, target dates and explicit acceptance.

# 30. Document Governance

Suggested documentation structure:

`docs/ui-standards/`

- `README.md`
- `accounting-ui-standard.md`
- `design-tokens.md`
- `component-catalog.md`
- `ui-review-checklist.md`
- `accessibility.md`
- `accounting-regime-ui.md`
- `client-context-and-isolation.md`

Changes to this standard must record:

- Reason for change.
- Affected workspace.
- Affected user roles.
- Client operation impact.
- Accounting and regulatory impact.
- Security and database impact.
- Compatibility impact.
- Approval owner.

# 31. Final Governing Principle

The platform must provide:

- One employee workspace for managing accounting service operations.
- Multiple authorized client assignments per employee.
- One isolated accounting workspace per client.
- One dedicated accounting database per client.
- Client-specific accounting regimes and configurations.
- Legally grounded regime assessment and client-authorized decisions.
- Workload assessment based on business characteristics and transaction volume.
- Traceable accounting, tax, review and service operations.

**The final product principle:**

**One employee can serve many clients. Each client remains an independent accounting environment. Each client has its own legally applicable accounting regime, assessed with professional advice and authorized according to the client's decision process.**

**Make switching between clients easy. Make crossing client boundaries impossible without explicit authorization.**