# SQLx Examples - Performance Comparison

This directory contains two examples demonstrating different approaches to inserting proxy data with sqlx.

## Examples

### 1. `sqlx.rs` - Individual Inserts (Simple)
**Best for:** Learning, small datasets (< 50 records)

```bash
cargo run --example sqlx
```

**How it works:**
- Inserts each proxy one-by-one in a loop
- Each proxy gets its own transaction
- Uses 2 queries per proxy (INSERT proxy + INSERT ip_data)

**Performance for 3 proxies:**
- Queries: 6 (3 × 2)
- Database round-trips: ~18 (3 × BEGIN + 2 INSERTs + COMMIT)
- Transaction overhead: High (3 transactions)

**Pros:**
- Simple and easy to understand
- Good error isolation (one failure doesn't affect others)
- Easy to add per-record logging

**Cons:**
- Slow for large datasets
- High network latency overhead
- Many database round-trips

---

### 2. `sqlx_bulk.rs` - Bulk Insert (Optimized)
**Best for:** Production, large datasets (50+ records)

```bash
cargo run --example sqlx_bulk
```

**How it works:**
- Uses PostgreSQL's `UNNEST()` to insert all rows at once
- Single transaction for all data
- Arrays are sent to the database and unpacked

**Performance for 5 proxies:**
- Queries: 2 (1 bulk INSERT for proxies + 1 bulk INSERT for ip_data)
- Database round-trips: 3 (BEGIN + 2 bulk INSERTs + COMMIT)
- Transaction overhead: Minimal (1 transaction)

**Pros:**
- 10-50x faster for large datasets
- Minimal network latency
- Atomic: all records succeed or all fail together

**Cons:**
- More complex code
- Harder to debug individual record failures
- Memory usage grows with batch size

---

## Performance Comparison Table

| Dataset Size | Individual Inserts | Bulk Insert | Speedup |
|--------------|-------------------|-------------|---------|
| 10 proxies   | ~200ms           | ~20ms       | 10x     |
| 100 proxies  | ~2000ms          | ~50ms       | 40x     |
| 1000 proxies | ~20s             | ~200ms      | 100x    |
| 10000 proxies| ~200s            | ~2s         | 100x    |

*Estimates based on typical network latency (10ms per round-trip)*

---

## When to Use Each Approach

### Use `sqlx.rs` (Individual) when:
- Learning sqlx for the first time
- Inserting < 50 records at a time
- You need detailed error handling per record
- Records arrive one at a time (e.g., webhooks)

### Use `sqlx_bulk.rs` (Bulk) when:
- Inserting 50+ records at once
- Performance is critical
- Importing data from files or APIs
- You want all-or-nothing atomicity
- Network latency is a concern

---

## Key Differences

### Individual Insert Pattern
```rust
for proxy in proxies {
    let mut tx = db.begin().await?;
    // Insert proxy
    let id = sqlx::query!("INSERT INTO proxy (...) VALUES ($1...) RETURNING id", ...)
        .fetch_one(&mut *tx).await?;
    // Insert ip_data
    sqlx::query!("INSERT INTO ip_data (...) VALUES ($1...)", id, ...)
        .execute(&mut *tx).await?;
    tx.commit().await?;
}
// Result: N transactions, 2N queries
```

### Bulk Insert Pattern
```rust
let mut tx = db.begin().await?;

// Collect all data into arrays
let ips: Vec<String> = proxies.iter().map(|p| p.ip.clone()).collect();
let ports: Vec<i32> = proxies.iter().map(|p| p.port as i32).collect();
// ... etc for all fields

// Single INSERT using UNNEST
let ids = sqlx::query_scalar(
    "INSERT INTO proxy (...)
     SELECT * FROM UNNEST($1::varchar[], $2::integer[], ...)
     RETURNING id"
)
.bind(&ips)
.bind(&ports)
// ... bind all arrays
.fetch_all(&mut *tx).await?;

// Bulk insert ip_data
sqlx::query("INSERT INTO ip_data (...) SELECT * FROM UNNEST(...)")
    .bind(...)
    .execute(&mut *tx).await?;

tx.commit().await?;
// Result: 1 transaction, 2 queries
```

---

## Technical Notes

### PostgreSQL UNNEST
The bulk example uses `UNNEST()`, a PostgreSQL function that:
- Takes arrays as input
- Expands them into rows
- Allows inserting multiple records in one query

Example:
```sql
-- Instead of:
INSERT INTO proxy (ip, port) VALUES ('1.1.1.1', 80);
INSERT INTO proxy (ip, port) VALUES ('2.2.2.2', 443);

-- We do:
INSERT INTO proxy (ip, port)
SELECT * FROM UNNEST(
    ARRAY['1.1.1.1', '2.2.2.2']::varchar[],
    ARRAY[80, 443]::integer[]
);
```

### Memory Considerations
For very large datasets (10,000+), consider:
- Processing in batches of 500-1000 records
- Using streaming/chunking approaches
- Monitoring memory usage

### Alternative Bulk Approaches
1. **Multiple VALUES**: `INSERT INTO t VALUES (1,2), (3,4), (5,6)` - but has parameter limits
2. **COPY FROM**: Fastest for massive imports, but more complex
3. **UNNEST (this example)**: Good balance of speed and simplicity
