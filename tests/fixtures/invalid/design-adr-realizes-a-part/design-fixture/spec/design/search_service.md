---
id: search_service
title: "SearchService"
type: data_schema
object: data_schema
---
# [search_service] SearchService

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| service_id | UUID | 1..1 | identity |

## Schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "SearchService",
  "type": "object",
  "required": ["service_id"],
  "properties": { "service_id": { "type": "string", "format": "uuid" } },
  "additionalProperties": false
}
```
