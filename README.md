<h1 align="center"><img height="36" src="https://about.bofe.app/icon.svg"/>&nbsp;<b>Bofe</b></h1>

<p align="center">Cloud storage platform</p>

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

**Bofe** is a free and open-source cloud storage platform backend built with Rust. It provides a secure, self-hostable foundation for file storage and management with a modern GraphQL API.

> [!NOTE]
> This repository contains **only the backend** of the project.
>
> - To see the frontend (mobile/web) application, go to [github.com/bofe-dev/bofe-app](https://github.com/bofe-dev/bofe-app).

## Features

- [x] Upload files with progress tracking
- [x] Create, rename, and delete folders
- [x] Organize files in hierarchical folder structure
- [ ] File metadata management
- [x] Thumbnail generation for images and videos
- [x] PDF preview support
- [x] User registration and authentication
- [x] Session management with JWT tokens
- [x] File session tokens for temporary access
- [x] Email confirmation system
- [x] Password recovery
- [x] Async GraphQL API with fine-grained access control
- [x] REST-like file upload endpoints
- [ ] WebSocket support for real-time updates
- [ ] File application management for third-party integrations
- [x] Background job processing queue
- [x] Local filesystem storage with blob management
- [x] File chunking for large uploads
- [x] Automatic thumbnail generation
- [x] Media processing (images, videos, PDFs)
- [x] Redis-based caching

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

| Name                          | Type    | Default                                      | Packages        |
| ----------------------------- | ------- | -------------------------------------------- | --------------- |
| API_ADDRESS                   | String  | 127.0.0.1:8000                               | api             |
| API_CLIENT_IP_SOURCE          | String  | ConnectInfo                                  | api             |
| APPLICATION_JWE_TTL_SECS      | Number  | 3600                                         | api             |
| APPLICATION_JWT_TTL_SECS      | Number  | 3600                                         | api             |
| BLOB_MAX_SIZE_BYTES           | Number  | 104857600                                    | api             |
| BLOB_BASE_PATH                | String  | ./storage/blobs/                             | api,monitor     |
| CACHE_REDIS_URL               | String  | redis://127.0.0.1:6379/0                     | api,monitor     |
| CACHE_TTL_SECS                | Number  | 3600                                         | api,monitor     |
| CONFIRMATION_CODE_LENGTH      | Number  | 6                                            | api             |
| DATABASE_MAX_CONNECTIONS      | Number  | 5                                            | api,monitor     |
| DATABASE_URL                  | String  | postgres://bofe:bofe@127.0.0.1:5432/bofe_dev | api,monitor     |
| FILE_APPLICATION_JWE_TTL_SECS | Number  | 3600                                         | api             |
| FILE_APPLICATION_JWT_TTL_SECS | Number  | 3600                                         | api             |
| FILE_SESSION_TOKEN_MIN_LENGTH | Number  | 32                                           | api             |
| FILE_SESSION_TOKEN_MAX_LENGTH | Number  | 64                                           | api             |
| FILE_SESSION_TTL_SECS         | Number  | 86400                                        | api             |
| FILE_BASE_URL                 | String  | http://127.0.0.1:8000/files/                 | api             |
| MAILER_ENABLE                 | Boolean | false                                        | monitor         |
| MAILER_SENDER_ADDRESS         | String  | Bofe dev <no-reply@localhost>                | monitor         |
| MAILER_SMTP_ADDRESS           | String  | localhost                                    | monitor         |
| MAILER_SMTP_PASSWORD          | String  |                                              | monitor         |
| MAILER_SMTP_SECURITY          | String  | none                                         | monitor         |
| MAILER_SMTP_USERNAME          | String  |                                              | monitor         |
| MAILER_SUPPORT_EMAIL_ADDRESS  | String  | support@localhost                            | monitor         |
| MONITOR_REDIS_URL             | String  | redis://127.0.0.1:6379/1                     | api,cli,monitor |
| SESSION_TOKEN_MIN_LENGTH      | Number  | 64                                           | api             |
| SESSION_TOKEN_MAX_LENGTH      | Number  | 128                                          | api             |
| SESSION_TTL_SECS              | Number  | 2592000                                      | api             |

## License

This project is open-source and available under the GNU Affero General Public License v3.0 (AGPL v3). Please see the [LICENSE](https://github.com/bofe-dev/bofe/blob/main/LICENSE) file for more information.
