# Claude.md

## Project Overview

This is a full-stack platform with the following core modules:

- Authentication
- Forum
- Wiki
- Software Hub
- Robot Management
- Groups
- Notifications
- Admin Panel
- Onboarding
- Dashboard
- Search

Additional requirements:

- i18n: English / Chinese
- client-side error capture
- in-app feedback modal
- GDPR data export
- session management with login history

## Tech Stack

### Frontend
- React
- TypeScript
- Zustand
- TanStack Query
- Tailwind CSS

### Backend
- Rust
- MVC architecture
- REST API only
- No database for now
- Use in-memory mock data / hardcoded sample data for development and debugging
- Backend should focus on API delivery for frontend integration

---

## Architecture Rules

### Overall principles
- Use clear separation of concerns
- Follow MVC architecture in backend
- Keep frontend and backend loosely coupled through REST APIs
- Do not introduce a real database, ORM, migration system, or external persistence layer
- All data should be mocked in memory or stored in static sample files for debugging
- Build code that is easy to later replace with a real database

### Backend MVC requirements
Use this structure:

- `models/` → domain types, DTOs, request/response structs, mock data schemas
- `controllers/` → HTTP handlers, request parsing, response formatting
- `services/` → business logic
- `routes/` → route registration
- `middleware/` → auth, role checking, logging, error handling
- `utils/` → helper functions
- `app_state/` → shared in-memory application state and mock repositories

Controller should be thin.  
Business logic should live in services.  
Mock data access should be abstracted behind repository-like functions or state helpers.

### Frontend requirements
Use this structure:

- `features/` by domain/module
- `components/` for shared UI
- `pages/` for route-level pages
- `store/` for Zustand global state
- `api/` for request functions
- `hooks/` for custom hooks
- `types/` for shared TS types
- `i18n/` for localization resources

Use:
- Zustand for client global UI/auth/session state
- TanStack Query for server state, fetching, caching, retry, invalidation
- React Router for page routing
- Tailwind for styling

---

## What Claude Should Do

When helping with this project, follow these rules:

1. Prioritize backend API completion first so frontend can integrate quickly
2. Do not build a real database
3. Always generate realistic mock data for every module
4. Expose clean REST APIs for frontend usage
5. When building backend, include:
   - route
   - controller
   - service
   - model
   - mock data
6. When building frontend, consume the backend APIs using:
   - TanStack Query for fetching
   - Zustand for auth/session/UI state
7. Keep code modular and production-style even though data is mocked
8. Prefer incremental delivery: complete one module end-to-end before starting the next
9. For each module, clearly define:
   - types
   - sample data
   - API endpoints
   - request/response format
   - frontend integration points
10. Do not generate placeholder pseudo-code unless explicitly asked; generate runnable code as much as possible

---

## Backend Expectations

### Backend goal
Build a Rust backend that returns mock API responses for frontend development.

### Important constraints
- No PostgreSQL
- No MySQL
- No MongoDB
- No Redis unless explicitly requested later
- No Prisma / Diesel / SQLx persistence setup for now
- No migrations
- No authentication dependency on database records
- Use in-memory mock data and shared state only

### Recommended Rust backend approach
Prefer:
- `axum` for REST API
- `serde` for serialization
- `tokio` for async runtime
- `tower-http` for CORS / tracing if needed
- `uuid` for ids
- `chrono` for timestamps

### Data strategy
For every module:
- define domain structs
- create sample mock records
- store them in memory
- expose service methods for CRUD-like behavior where useful
- make responses stable and frontend-friendly

### API response style
Use consistent JSON response shapes like:

```json
{
  "success": true,
  "message": "Fetched successfully",
  "data": {}
}



### 1. Authentication & Account System
DexHub uses a dual authentication approach. Primary login flows through **WorkOS AuthKit** for enterprise-grade OAuth SSO — the frontend redirects to `/api/auth/workos/authorize`, WorkOS handles the identity flow, and a callback returns a JWT (HS256) stored client-side. For additional security, users can enroll in **TOTP-based MFA** (two-factor authentication) using any authenticator app. The backend verifies time-based codes via the `totp-rs` crate, with enrollment, verification, and unenrollment endpoints.
**Role-based access control** supports three tiers: admin, moderator, and member. Middleware enforces `require_auth` (mandatory) or `optional_auth` (enhanced results for logged-in users) at the route level. Passwords are hashed with Argon2, and sensitive MFA secrets are encrypted with AES-GCM.
The **Account module** provides full profile management — username, display name, bio, and avatar (uploaded image or emoji with color picker). Users can view login history across devices, manage active sessions (list/revoke individual or all), request GDPR-compliant data exports, and perform soft-delete account deactivation with reactivation capability or permanent self-deletion.
### 2. Forum / Discussion Platform
The forum is the largest module with 40+ API endpoints. Content is organized into **categories** (name, slug, color, icon, display order) containing **topics** with rich HTML content powered by a TipTap-based editor supporting markdown, code blocks, tables, mentions, and YouTube embeds.
**Topic management** includes admin controls to pin/unpin (highlight important discussions), lock/unlock (prevent further replies), and hide/unhide (remove from public view). Each topic tracks view counts and supports a **tagging system** — multiple tags per post with a combobox autocomplete UI for selection.
**Replies** support nested threading and a Q&A pattern where authors or moderators can mark a reply as the **accepted solution**. Individual replies can be hidden for moderation purposes. Users can add **emoji reactions** to both topics and replies, with reaction counts aggregated per emoji type.
**Bookmarking** lets users save topics for later reference. A dedicated **moderation dashboard** provides a content review queue with a report system — users submit reports with reasons and descriptions, moderators review and resolve/dismiss, and all moderation actions are logged with actor attribution.
### 3. Wiki / Documentation System
The wiki provides a **hierarchical documentation system** with parent-child page relationships, allowing teams to build structured knowledge bases. Pages use slug-based URLs for SEO-friendly navigation and support reordering within the hierarchy.
A **draft/publish workflow** separates work-in-progress content from published pages. Authors write and iterate in draft mode, then publish when ready. Every edit creates a new entry in the **version history** with an incremental version number, editor attribution, and a change summary describing what was modified. Users can retrieve and compare any previous version.
Content creation uses the same TipTap rich-text editor as the forum, ensuring a consistent editing experience. Access control restricts wiki creation to users with `@dexmate.ai` email addresses, while all authenticated users have read access. Full-text search enables discovery across all published wiki pages.
### 4. Software Hub / Package Registry
The Software Hub serves as a **package registry** for distributing tools and applications. Each package has metadata including name, slug, description, category, tags, icon, repository URL, and an author. Packages can be marked as **featured** for homepage promotion, and download counts are tracked automatically.
**Multi-platform versioning** is a key differentiator — each package version specifies platform compatibility (Windows, macOS, Linux, etc.) with platform-specific download URLs, file sizes, and integrity hashes. Changelogs document what changed between versions.
A **review system** enables community feedback with 1–5 star ratings and written reviews (title + body). Users can edit or delete their own reviews. Aggregate ratings help surface quality packages. Discovery is supported through name/description search and category filtering.
### 5. Robot Management System
DexHub includes a full **device lifecycle management** system for robotic devices. Each robot is registered with a serial number (unique identifier), name, model, firmware version, IP address, and connection status (online/offline/error). Configuration is stored as flexible JSON.
**API key management** enables programmatic robot control — administrators generate named keys with optional expiration dates, and the system tracks last-used timestamps. Keys can be **rotated** (generate a new key while invalidating the old one) or **revoked** entirely, supporting security best practices.
**Permission grants** control who can access each robot at a granular level. Permissions can be assigned to individual users or to entire groups, enabling team-based device sharing. Connection management provides connect/disconnect operations with real-time status monitoring.
**Remote robot control** is a core capability — users can connect to, manage, and control robots whether they are online or offline. The platform tracks live connection state and enables operators to issue commands, update configurations, and monitor device health remotely. **Annual certificate renewal** ensures each robot's authentication credentials stay valid — the system tracks certificate expiration and facilitates renewal workflows to maintain secure, uninterrupted device communication.
### 6. Groups & Team Management
Groups enable **team collaboration** across the platform. Each group has a name, description, and flexible JSON metadata. Group membership includes role differentiation (member vs. admin within the group).
The **invitation system** supports two flows: direct invite by user ID or email-based invitations. Invitations generate unique tokens with configurable expiration dates. Recipients can accept or decline, and pending invitations can be deleted by group admins. This system enables both internal team formation and external collaborator onboarding.
### 7. Notifications & Preferences
The notification system delivers **in-app notifications** with type-based categorization, title, body, and metadata. Notifications track read/unread status with endpoints for marking individual or all notifications as read, plus an unread count for badge displays.
**Granular preference controls** let users configure notifications per type and per channel (in-app, email, SMS). Users can enable or disable specific notification types entirely or adjust delivery channels individually. Bulk preference updates simplify initial setup.
### 8. Admin Dashboard & Governance
The admin panel provides a **unified management interface** accessible only to admin-role users, with sidebar navigation across multiple sections.
**User management** enables admins to search/paginate all users, view detailed profiles, and update roles (admin/moderator/member) or status (active/suspended/banned). Community health metrics track per-user post counts, like counts, flag counts, and warning counts.
**Audit logging** maintains a complete trail of system actions — every significant operation records the action type, resource type, resource ID, actor, timestamp, and metadata. Logs are filterable by action and resource type for investigation.
**Content moderation** includes a review queue for flagged content, bulk action capabilities, and community rules management (create/update/delete platform policies). Forum-specific administration handles category management and forum rules.
**System settings** provide global platform configuration with persistence.
### 9. Onboarding System
New users experience a **phased onboarding workflow** with multiple task types: slides, videos, text content, and interactive elements. Tasks can be marked as required or optional, with defined ordering within each phase.
Phases group related tasks (e.g., Unboxing, Power On, Network Setup) into expandable/collapsible sections. The UI shows **progress indicators** per phase and overall completion percentage. Users can skip onboarding entirely if preferred. An intro splash screen welcomes new users with illustration and start/skip options.
### 10. Dashboard & Analytics
The dashboard serves as the **landing page** after login, aggregating activity across all modules. Public summary endpoints provide forum post counts, wiki page counts, and software package statistics without authentication.
Authenticated endpoints deliver **personalized content**: user-specific statistics (personal activity metrics), a curated activity feed showing relevant updates across modules, and platform-wide system statistics for admins.
### 11. Search & Discovery
**Global search** queries across all content types simultaneously — forum posts, wiki pages, software packages, and users — returning unified results. A dedicated **user search** endpoint supports finding users by username or email. The search modal (Cmd+K) provides quick access from anywhere in the application.
### 12. Cross-Cutting Capabilities
**Internationalization**: Paraglide.js provides compile-time i18n with English (default) and Chinese (zh-CN) support. Language preference persists via localStorage and Zustand store. All navigation labels and UI strings are translatable.
**Client-side error capture**: Automatic capture of `window.onerror` and `unhandledrejection` events, batched with 500ms debounce, deduplicated within 10-second windows, and sent to `/api/client-error`. The backend logs errors via structured tracing with stack trace previews.
**In-app feedback modal**: Users press Cmd+. to open a rich-text feedback form (NovelEditor-based). Reports auto-detect the current module from the URL path and include page URL, user agent, user ID, and recent console errors. Submitted as `user_report` level to the client-error endpoint.
**Security**: HTML sanitization via Ammonia (XSS prevention), rate limiting via Governor, CORS configuration, request ID propagation for distributed tracing, and unified error response formatting with field-level validation details.
**Infrastructure**: AWS CDK deploys to ECS Fargate with CodeDeploy for blue/green deployments, CloudWatch for monitoring, PostgreSQL on RDS, and Docker containerization. DNS runs through Cloudflare with full strict SSL. The backend compiles to a single static binary with ~10MB memory footprint.
 