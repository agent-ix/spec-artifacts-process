---
id: HARM-001
title: "ConsumerActsOnCorruptData"
type: harm
object: harm
relationships:
  - target: SIT-001
    type: arises_from
---
# [HARM-001] ConsumerActsOnCorruptData

## Description

A consumer acts on corrupt data and produces a wrong result for its user.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| harm_id | UUID | 1..1 | identity |
| description | String | 1..1 | minLength: 1 |
