# Shipping app: one label across two replicas

Proposed local integration fixture. Two instances of the same Neo.Web application listen on different ports. Each can accept a shipment, read its status, publish pending work and consume from the durable `shipping.labels` queue. Start with one durable effect: a label is a PostgreSQL row with a stable identifier and contents. Printing a physical label or buying postage would require an idempotency contract with that external provider.

## Starter application: quote a parcel

The [shipping quote sample](../../samples/web/shipping/) precedes fulfillment. One Neo.Web process accepts a destination and weight through a localized HTML form. An injected PostgreSQL service looks up the country's rate per kilogram. This stage exercises server rendering, form submission and the database without creating a shipment. The following increments concern the later label workflow.

## What we can reuse

| Capability | Existing evidence | Work for the sample |
| --- | --- | --- |
| HTTP routing and JSON | [WebDemo](../../samples/web/src/WebDemo/Main.rvn) registers typed GET and POST endpoints. The [shipping sample](../../samples/shipping-labels/ShippingLabels/Shipment.rvn) provides a mass value and JSON converter. | Accept shipments and expose their committed status through either replica. |
| SQL and transactions | The [people sample](../../samples/postgresql-people/Main.rvn) binds SQL parameters. [PostgresConnection](../../runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/System/Data/PostgreSql/PostgresConnection.rvn) supports Execute, Begin, Commit and Rollback. | Use separate sessions for concurrent work. Exercise unique constraints, conflict handling and row locking against a real server. |
| Process topology | The [PostgreSQL binding](../../runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/System/Data/PostgreSql/PostgresDatabase.rvn) currently connects to 127.0.0.1 with trust authentication. | Run both replicas on the host. Expose the test database on loopback. Assign replica IDs and ports in the test harness. |
| Broker access | The repository has socket support and no RabbitMQ client binding. | Add a small provider-specific prototype library and qualify it against RabbitMQ before wiring it into Neo.Web. |

## Build in four testable increments

1. **Prove the database invariant first.** Create `shipments` and `labels`. Make `labels.shipment_id` both a foreign key and the primary key. Use a parameterized `INSERT ... ON CONFLICT (shipment_id) DO NOTHING`. Derive the ready state from the presence of the label. Run two workers on independent database connections with the same shipment ID. Both must finish successfully and a fresh connection must see exactly one label with the original ID and contents. Also roll back the first insert and verify the second worker can create the label. [PostgreSQL INSERT](https://www.postgresql.org/docs/current/sql-insert.html)
2. **Qualify a prototype RabbitMQ binding in isolation.** Follow the PostgreSQL binding's approach: give Raven callers a small provider-specific API with async operations and typed failures. Start with a local connection, declaration of one durable queue, publishing a persistent UTF-8 job to that queue with mandatory routing and publisher confirmation, and consuming with manual acknowledgement and prefetch one. A delivery owns its channel-scoped acknowledgement. Support closing the consumer with work outstanding. Test delivery, an unroutable publish, and redelivery to a second consumer after disconnect. Keep shipment IDs and SQL outside this library. [RabbitMQ acknowledgements and confirms](https://www.rabbitmq.com/docs/confirms)
3. **Connect HTTP acceptance to durable publication.** In one SQL transaction, insert the shipment and one pending outbox row keyed by shipment ID. Return HTTP 202 with a status URL after commit. For this low-volume prototype each relay locks one pending row with `FOR UPDATE SKIP LOCKED`, publishes with a bounded confirmation deadline and marks the row sent before committing. A return, negative confirm or unknown outcome leaves it pending for retry with backoff. Holding the lock across that bounded call keeps replica coordination simple. A crash after confirmation can publish the job again. The job carries the same shipment ID on every attempt. HTTP retries that create separate shipments are a separate contract.
4. **Prove recovery through the whole app.** Each replica runs one consumer. Commit label creation, then acknowledge that individual delivery. If commit fails or its outcome is unknown, leave the delivery unacknowledged and close the channel so another consumer can recover it. The unique key also handles a duplicate published as a fresh delivery. Permanent invalid payloads should be reported and rejected without requeue so they cannot stall valid work.

## Acceptance test

Start A as the only active consumer and submit a shipment. Pause A at a test-only barrier immediately after the label commit and before acknowledgement. Record the label ID and contents from a separate connection. Start B, terminate A and observe B receive and acknowledge the same shipment job. Query the status endpoint on B, restart A, then query A. Both must report the original label. Assert one database row, identical contents, and zero ready and unacknowledged messages after the relay and consumers settle. Repeat with an intentionally duplicated publication to cover a fresh delivery tag. Run against real PostgreSQL and RabbitMQ on the interpreter and JIT.

Redis and WebSockets can be added once this fixture passes. The database, broker and two process logs provide all the evidence needed for this slice.

## Follow-up sample: retry a shipment POST through either replica

The [single-instance shipping sample](../../samples/web/shipping/#submit-a-shipment-once) implements the initial HTTP retry contract with a PostgreSQL uniqueness constraint. Two replicas, an outbox and background label creation remain future slices.

Give the client a way to retry after it loses a response. The proposed endpoint accepts an `Idempotency-Key` scoped to the customer and operation. Commit the key, normalized shipment inputs, shipment ID, outbox entry and acceptance result in one PostgreSQL transaction. Enforce uniqueness on the scoped key. A repeat with the same inputs returns the original 202 and status URL. Reusing the key with different inputs returns 409. Define and document how long keys are honored before enabling expiry. The [ASP.NET Core example](https://milanjovanovic.tech/blog/implementing-idempotent-rest-apis-in-aspnetcore) illustrates response replay and the race between concurrent cache misses.

Prototype an injectable distributed cache with asynchronous lookup, write with expiry, and removal. A lookup should distinguish a miss from a provider failure. Start with Redis for shipment status reads shared across replicas. Read PostgreSQL on a miss or Redis outage, and invalidate cached status after a committed change. Keep HTTP keys, response replay and SQL transactions in the application. Redis expiry or eviction must leave the one-shipment guarantee intact.

Drive two replicas with the same key concurrently, then drop a response after commit and repeat the POST on the other replica. Both successful responses must identify the original shipment. Verify one shipment and one outbox entry directly in PostgreSQL. Repeat after Redis eviction and during a Redis outage, and check that changing the destination with the same key produces a conflict. The worker redelivery test above independently verifies one label per shipment.
