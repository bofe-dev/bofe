<h1 align="center"><img height="36" src="https://about.bofe.app/icon.svg"/>&nbsp;<b>Bofe</b></h1>

<p align="center">Free and open-source cloud storage platform designed for privacy and user control.</p>

<p align="center">
  <a href="https://github.com/bofe-dev/bofe/blob/main/LICENSE">
    <img
      src="https://img.shields.io/github/license/bofe-dev/bofe?logo=open-source-initiative&logoColor=white&style=flat-square"
      alt="license"
    /></a>
  <a href="https://github.com/bofe-dev/bofe/commits/main">
    <img
      src="https://img.shields.io/github/last-commit/bofe-dev/bofe?logo=git&logoColor=white&style=flat-square"
      alt="last commit"
    /></a>
  <a href="https://github.com/bofe-dev/bofe/actions/workflows/ci.yaml">
    <img
      src="https://img.shields.io/github/actions/workflow/status/bofe-dev/bofe/ci.yaml?label=CI&logo=github&style=flat-square"
      alt="CI"
    /></a>
  <a href="https://github.com/bofe-dev/bofe/actions/workflows/cd.yaml">
    <img
      src="https://img.shields.io/github/actions/workflow/status/bofe-dev/bofe/cd.yaml?label=CD&logo=github&style=flat-square"
      alt="CD"
    /></a>
  <a href="https://github.com/bofe-dev/bofe/network/dependencies">
    <img
      src="https://img.shields.io/deps-rs/repo/github/bofe-dev/bofe?logo=dependabot&logoColor=white&style=flat-square"
      alt="dependencies"
    /></a>
  <a href="https://github.com/bofe-dev/bofe/releases/latest">
    <img
      src="https://img.shields.io/github/v/release/bofe-dev/bofe?include_prereleases&logo=rocket&logoColor=white&style=flat-square"
      alt="release"
    /></a>
</p>

**Bofe** is a free and open-source cloud storage platform backend built with Rust. It provides a secure foundation for file storage and management with a modern GraphQL API.

> [!NOTE]
> This repository contains **only the backend** of the project.
>
> - To see the frontend (mobile/web) application, go to [github.com/bofe-dev/bofe-app](https://github.com/bofe-dev/bofe-app).

## Features

- [x] File uploads through the GraphQL API
- [x] Create, rename, and delete files and folders
- [x] Organize files in a hierarchical folder structure
- [ ] File metadata management
- [x] Change file and folder visibility
- [x] Move items to trash, restore them, or delete them permanently
- [x] Thumbnail generation for images, videos, and PDF documents
- [x] Media processing for images, videos, and PDFs
- [x] REST endpoints for file, thumbnail, and avatar retrieval
- [x] User registration and authentication
- [x] Session management with tokens
- [ ] File session tokens for temporary access
- [x] Email confirmation, password recovery, and account notifications
- [x] Async GraphQL API with fine-grained access control
- [ ] WebSocket subscriptions for real-time updates
- [ ] File applications for third-party integrations
- [x] Usage-based billing with free and maximum quotas
- [x] Polar subscriptions with checkout, cancel, and restore
- [x] Background job processing queue
- [x] Local filesystem storage with blob management
- [x] Redis-based caching
- [ ] File chunking for large uploads

## Running

```bash
# Start the API server
cargo run --package bofe-api

# Start background workers
cargo run --package bofe-workers
```

## Build Requirements

- Rust 1.93.x
- PostgreSQL 18.x

## Run Requirements

- PostgreSQL 18.x
- Redis 8.x
- FFmpeg 7.x
- Poppler Utils 25.x

## Environment variables

| Name                           | Type    | Default                                                              |
| ------------------------------ | ------- | -------------------------------------------------------------------- |
| API_ADDRESS                    | String  | 127.0.0.1:8000                                                       |
| API_BASE_URL                   | String  | http://127.0.0.1:8000/                                               |
| API_CLIENT_IP_SOURCE           | String  | ConnectInfo                                                          |
| APPLICATION_JWE_TTL_SECS       | Number  | 3600                                                                 |
| APPLICATION_JWT_TTL_SECS       | Number  | 3600                                                                 |
| BILLING_FREE_QUOTA_BYTES       | Number  | 1073741824                                                           |
| BILLING_MAX_QUOTA_BYTES        | Number  | 107374182400                                                         |
| BILLING_PRICE_BYTE_HOUR        | String  | 0.000000000000013 USD                                                |
| BLOB_DIRECTORIES               | String  | ./storage/blobs/                                                     |
| BLOB_FONT_MONO_PATH            | String  | /usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf                  |
| BLOB_MAX_SIZE_BYTES            | Number  | 104857600                                                            |
| CACHE_REDIS_URL                | String  | redis://127.0.0.1:6379/0                                             |
| CACHE_TTL_SECS                 | Number  | 3600                                                                 |
| CONFIRMATION_CODE_LENGTH       | Number  | 6                                                                    |
| DATABASE_MAX_CONNECTIONS       | Number  | 5                                                                    |
| DATABASE_URL                   | String  | postgres://bofe:bofe@127.0.0.1:5432/bofe_dev                         |
| FILE_APPLICATION_JWE_TTL_SECS  | Number  | 3600                                                                 |
| FILE_APPLICATION_JWT_TTL_SECS  | Number  | 3600                                                                 |
| FILE_SESSION_TOKEN_MIN_LENGTH  | Number  | 32                                                                   |
| FILE_SESSION_TOKEN_MAX_LENGTH  | Number  | 64                                                                   |
| FILE_SESSION_TTL_SECS          | Number  | 3600                                                                 |
| IP_GEO_API_KEY                 | String  |                                                                      |
| MAILER_ENABLE                  | Boolean | false                                                                |
| MAILER_SENDER_ADDRESS          | String  | Bofe dev <no-reply@localhost>                                        |
| MAILER_SMTP_ADDRESS            | String  | localhost                                                            |
| MAILER_SMTP_PASSWORD           | String  |                                                                      |
| MAILER_SMTP_SECURITY           | String  | none                                                                 |
| MAILER_SMTP_USERNAME           | String  |                                                                      |
| MAILER_SUPPORT_EMAIL_ADDRESS   | String  | support@localhost                                                    |
| MONITOR_REDIS_URL              | String  | redis://127.0.0.1:6379/1                                             |
| OTEL_EXPORTER_OTLP_COMPRESSION | String  |                                                                      |
| OTEL_EXPORTER_OTLP_ENABLE      | Boolean | false                                                                |
| OTEL_EXPORTER_OTLP_ENDPOINT    | String  |                                                                      |
| OTEL_EXPORTER_OTLP_HEADERS     | String  |                                                                      |
| OTEL_EXPORTER_OTLP_PROTOCOL    | String  |                                                                      |
| POLAR_ACCESS_TOKEN             | String  |                                                                      |
| POLAR_BASE_URL                 | String  | https://sandbox-api.polar.sh/v1/                                     |
| POLAR_PRICE_UNIT               | String  | 0.000001 USD                                                         |
| POLAR_PRODUCT_ID               | String  |                                                                      |
| POLAR_SUCCESS_URL              | String  | http://127.0.0.1:8080/checkout-successful/?checkout_id={CHECKOUT_ID} |
| POLAR_WEBHOOK_SECRET           | String  |                                                                      |
| SESSION_TOKEN_MIN_LENGTH       | Number  | 64                                                                   |
| SESSION_TOKEN_MAX_LENGTH       | Number  | 128                                                                  |
| SESSION_TTL_SECS               | Number  | 2592000                                                              |

## License

This project is open-source and available under the GNU Affero General Public License v3.0 (AGPL v3). Please see the [LICENSE](https://github.com/bofe-dev/bofe/blob/main/LICENSE) file for more information.
