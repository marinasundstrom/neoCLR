---
uid: N:System.Data.PostgreSql
---

> **Preview availability** — This API reference describes the development libraries.

## Local PostgreSQL binding

PostgresDatabase implements System.Data.Sql.SqlDatabase over PostgreSQL protocol 3.0.
The default host is 127.0.0.1. Supply an IPv4 address or DNS name to connect to a trust-authenticated server on an isolated development network. Statements
use positional `$1` parameters and return owned buffered UTF-8 rows. See the
[SQL member reference](/docs/sql.html) for limits and unsupported features.
