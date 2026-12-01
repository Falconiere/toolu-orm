# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.13.0](https://github.com/Falconiere/toolu-orm/compare/v0.12.0...v0.13.0) - 2026-12-01

### `toolu-orm-cli`

#### Added
- *(query)* render portable L2 top-k as Lance SQL ([#286](https://github.com/Falconiere/toolu-orm/pull/286))
- *(vector)* render portable top-k with sqlite-vec ([#287](https://github.com/Falconiere/toolu-orm/pull/287))
- *(vector)* render portable L2 top-k on pgvector ([#284](https://github.com/Falconiere/toolu-orm/pull/284))
- *(lancedb)* create supported tables from schema declarations ([#277](https://github.com/Falconiere/toolu-orm/pull/277))
- *(vector)* define portable L2 top-k contract ([#275](https://github.com/Falconiere/toolu-orm/pull/275))
- *(query)* execute portable SELECT through selected session ([#274](https://github.com/Falconiere/toolu-orm/pull/274))
- *(rows)* derive FromRow for Lance results ([#258](https://github.com/Falconiere/toolu-orm/pull/258))
- *(core)* encode checked f32 vectors for three backends ([#164](https://github.com/Falconiere/toolu-orm/pull/164)) ([#263](https://github.com/Falconiere/toolu-orm/pull/263))

#### Fixed
- *(sqlite)* patch SQLite and refresh review workflows ([#271](https://github.com/Falconiere/toolu-orm/pull/271))

#### Other
- Trim ORM dependencies, share migration and test code, and rename agent instructions ([#272](https://github.com/Falconiere/toolu-orm/pull/272))

### `toolu-orm`

#### Added
- *(query)* render portable L2 top-k as Lance SQL ([#286](https://github.com/Falconiere/toolu-orm/pull/286))
- *(vector)* render portable top-k with sqlite-vec ([#287](https://github.com/Falconiere/toolu-orm/pull/287))
- *(vector)* render portable L2 top-k on pgvector ([#284](https://github.com/Falconiere/toolu-orm/pull/284))
- *(lancedb)* create supported tables from schema declarations ([#277](https://github.com/Falconiere/toolu-orm/pull/277))
- *(vector)* define portable L2 top-k contract ([#275](https://github.com/Falconiere/toolu-orm/pull/275))
- *(query)* execute portable SELECT through selected session ([#274](https://github.com/Falconiere/toolu-orm/pull/274))
- *(rows)* derive FromRow for Lance results ([#258](https://github.com/Falconiere/toolu-orm/pull/258))
- *(core)* encode checked f32 vectors for three backends ([#164](https://github.com/Falconiere/toolu-orm/pull/164)) ([#263](https://github.com/Falconiere/toolu-orm/pull/263))

#### Fixed
- *(sqlite)* patch SQLite and refresh review workflows ([#271](https://github.com/Falconiere/toolu-orm/pull/271))

#### Other
- Trim ORM dependencies, share migration and test code, and rename agent instructions ([#272](https://github.com/Falconiere/toolu-orm/pull/272))

### `toolu-orm-query`

#### Added
- *(query)* render portable L2 top-k as Lance SQL ([#286](https://github.com/Falconiere/toolu-orm/pull/286))
- *(vector)* render portable top-k with sqlite-vec ([#287](https://github.com/Falconiere/toolu-orm/pull/287))
- *(query)* run bound Lance full-text search ([#285](https://github.com/Falconiere/toolu-orm/pull/285))
- *(vector)* render portable L2 top-k on pgvector ([#284](https://github.com/Falconiere/toolu-orm/pull/284))
- *(lancedb)* create supported tables from schema declarations ([#277](https://github.com/Falconiere/toolu-orm/pull/277))
- *(vector)* define portable L2 top-k contract ([#275](https://github.com/Falconiere/toolu-orm/pull/275))
- *(query)* execute portable SELECT through selected session ([#274](https://github.com/Falconiere/toolu-orm/pull/274))
- *(rows)* derive FromRow for Lance results ([#258](https://github.com/Falconiere/toolu-orm/pull/258))
- *(core)* encode checked f32 vectors for three backends ([#164](https://github.com/Falconiere/toolu-orm/pull/164)) ([#263](https://github.com/Falconiere/toolu-orm/pull/263))

#### Fixed
- *(sqlite)* patch SQLite and refresh review workflows ([#271](https://github.com/Falconiere/toolu-orm/pull/271))

#### Other
- *(query)* run typed GROUP BY and HAVING on real Lance ([#290](https://github.com/Falconiere/toolu-orm/pull/290))
- *(query)* cover typed Lance joins ([#289](https://github.com/Falconiere/toolu-orm/pull/289))
- *(query)* cover portable Lance select paging ([#283](https://github.com/Falconiere/toolu-orm/pull/283))
- Trim ORM dependencies, share migration and test code, and rename agent instructions ([#272](https://github.com/Falconiere/toolu-orm/pull/272))

### `toolu-orm-macros`

#### Added
- *(query)* render portable L2 top-k as Lance SQL ([#286](https://github.com/Falconiere/toolu-orm/pull/286))
- *(vector)* render portable top-k with sqlite-vec ([#287](https://github.com/Falconiere/toolu-orm/pull/287))
- *(vector)* render portable L2 top-k on pgvector ([#284](https://github.com/Falconiere/toolu-orm/pull/284))
- *(lancedb)* create supported tables from schema declarations ([#277](https://github.com/Falconiere/toolu-orm/pull/277))
- *(vector)* define portable L2 top-k contract ([#275](https://github.com/Falconiere/toolu-orm/pull/275))
- *(query)* execute portable SELECT through selected session ([#274](https://github.com/Falconiere/toolu-orm/pull/274))
- *(rows)* derive FromRow for Lance results ([#258](https://github.com/Falconiere/toolu-orm/pull/258))
- *(core)* encode checked f32 vectors for three backends ([#164](https://github.com/Falconiere/toolu-orm/pull/164)) ([#263](https://github.com/Falconiere/toolu-orm/pull/263))

#### Fixed
- *(sqlite)* patch SQLite and refresh review workflows ([#271](https://github.com/Falconiere/toolu-orm/pull/271))

#### Other
- Trim ORM dependencies, share migration and test code, and rename agent instructions ([#272](https://github.com/Falconiere/toolu-orm/pull/272))

### `toolu-orm-connection`

#### Added
- *(query)* render portable L2 top-k as Lance SQL ([#286](https://github.com/Falconiere/toolu-orm/pull/286))
- *(lancedb)* add, rename and drop columns safely ([#288](https://github.com/Falconiere/toolu-orm/pull/288))
- *(vector)* render portable top-k with sqlite-vec ([#287](https://github.com/Falconiere/toolu-orm/pull/287))
- *(vector)* render portable L2 top-k on pgvector ([#284](https://github.com/Falconiere/toolu-orm/pull/284))
- *(lancedb)* create supported tables from schema declarations ([#277](https://github.com/Falconiere/toolu-orm/pull/277))
- *(vector)* define portable L2 top-k contract ([#275](https://github.com/Falconiere/toolu-orm/pull/275))
- *(query)* execute portable SELECT through selected session ([#274](https://github.com/Falconiere/toolu-orm/pull/274))
- *(rows)* derive FromRow for Lance results ([#258](https://github.com/Falconiere/toolu-orm/pull/258))
- *(core)* encode checked f32 vectors for three backends ([#164](https://github.com/Falconiere/toolu-orm/pull/164)) ([#263](https://github.com/Falconiere/toolu-orm/pull/263))

#### Fixed
- *(sqlite)* patch SQLite and refresh review workflows ([#271](https://github.com/Falconiere/toolu-orm/pull/271))

#### Other
- Trim ORM dependencies, share migration and test code, and rename agent instructions ([#272](https://github.com/Falconiere/toolu-orm/pull/272))

### `toolu-orm-sqlite-vec-register`

#### Added
- *(query)* render portable L2 top-k as Lance SQL ([#286](https://github.com/Falconiere/toolu-orm/pull/286))
- *(vector)* render portable top-k with sqlite-vec ([#287](https://github.com/Falconiere/toolu-orm/pull/287))
- *(vector)* render portable L2 top-k on pgvector ([#284](https://github.com/Falconiere/toolu-orm/pull/284))
- *(lancedb)* create supported tables from schema declarations ([#277](https://github.com/Falconiere/toolu-orm/pull/277))
- *(vector)* define portable L2 top-k contract ([#275](https://github.com/Falconiere/toolu-orm/pull/275))
- *(query)* execute portable SELECT through selected session ([#274](https://github.com/Falconiere/toolu-orm/pull/274))
- *(rows)* derive FromRow for Lance results ([#258](https://github.com/Falconiere/toolu-orm/pull/258))
- *(core)* encode checked f32 vectors for three backends ([#164](https://github.com/Falconiere/toolu-orm/pull/164)) ([#263](https://github.com/Falconiere/toolu-orm/pull/263))

#### Fixed
- *(sqlite)* patch SQLite and refresh review workflows ([#271](https://github.com/Falconiere/toolu-orm/pull/271))

#### Other
- Trim ORM dependencies, share migration and test code, and rename agent instructions ([#272](https://github.com/Falconiere/toolu-orm/pull/272))

### `toolu-orm-core`

#### Added
- *(query)* render portable L2 top-k as Lance SQL ([#286](https://github.com/Falconiere/toolu-orm/pull/286))
- *(lancedb)* add, rename and drop columns safely ([#288](https://github.com/Falconiere/toolu-orm/pull/288))
- *(vector)* render portable top-k with sqlite-vec ([#287](https://github.com/Falconiere/toolu-orm/pull/287))
- *(vector)* render portable L2 top-k on pgvector ([#284](https://github.com/Falconiere/toolu-orm/pull/284))
- *(lancedb)* create supported tables from schema declarations ([#277](https://github.com/Falconiere/toolu-orm/pull/277))
- *(vector)* define portable L2 top-k contract ([#275](https://github.com/Falconiere/toolu-orm/pull/275))
- *(query)* execute portable SELECT through selected session ([#274](https://github.com/Falconiere/toolu-orm/pull/274))
- *(rows)* derive FromRow for Lance results ([#258](https://github.com/Falconiere/toolu-orm/pull/258))
- *(core)* encode checked f32 vectors for three backends ([#164](https://github.com/Falconiere/toolu-orm/pull/164)) ([#263](https://github.com/Falconiere/toolu-orm/pull/263))

#### Fixed
- *(sqlite)* patch SQLite and refresh review workflows ([#271](https://github.com/Falconiere/toolu-orm/pull/271))

#### Other
- Trim ORM dependencies, share migration and test code, and rename agent instructions ([#272](https://github.com/Falconiere/toolu-orm/pull/272))

## [0.12.0](https://github.com/Falconiere/toolu-orm/compare/v0.11.0...v0.12.0) - 2026-09-28

### `toolu-orm-cli`

#### Added
- *(schema)* table-level composite #[foreign_key(...)] on #[table] ([#265](https://github.com/Falconiere/toolu-orm/pull/265))
- *(query)* add explicit key-based MERGE ([#261](https://github.com/Falconiere/toolu-orm/pull/261))
- *(query)* reject unsupported Lance capabilities before execution ([#254](https://github.com/Falconiere/toolu-orm/pull/254))
- *(lancedb)* implement DbConnection for attached sessions ([#251](https://github.com/Falconiere/toolu-orm/pull/251))
- *(lancedb)* bind portable scalar values ([#197](https://github.com/Falconiere/toolu-orm/pull/197))
- *(lancedb)* attach and reopen local namespaces ([#195](https://github.com/Falconiere/toolu-orm/pull/195))
- *(query)* render SQL for session-selected dialect ([#194](https://github.com/Falconiere/toolu-orm/pull/194))
- *(lancedb)* load pinned Lance extension on startup ([#193](https://github.com/Falconiere/toolu-orm/pull/193))
- *(lancedb)* wire optional DuckDB feature ([#191](https://github.com/Falconiere/toolu-orm/pull/191))

#### Other
- decode DuckDB scalar result columns ([#252](https://github.com/Falconiere/toolu-orm/pull/252))
- execute portable writes through a shared session ([#253](https://github.com/Falconiere/toolu-orm/pull/253))
- *(lancedb)* prove missing extension fails startup ([#196](https://github.com/Falconiere/toolu-orm/pull/196))

### `toolu-orm`

#### Added
- *(schema)* table-level composite #[foreign_key(...)] on #[table] ([#265](https://github.com/Falconiere/toolu-orm/pull/265))
- *(query)* add explicit key-based MERGE ([#261](https://github.com/Falconiere/toolu-orm/pull/261))
- *(query)* reject unsupported Lance capabilities before execution ([#254](https://github.com/Falconiere/toolu-orm/pull/254))
- *(lancedb)* implement DbConnection for attached sessions ([#251](https://github.com/Falconiere/toolu-orm/pull/251))
- *(lancedb)* bind portable scalar values ([#197](https://github.com/Falconiere/toolu-orm/pull/197))
- *(lancedb)* attach and reopen local namespaces ([#195](https://github.com/Falconiere/toolu-orm/pull/195))
- *(query)* render SQL for session-selected dialect ([#194](https://github.com/Falconiere/toolu-orm/pull/194))
- *(lancedb)* load pinned Lance extension on startup ([#193](https://github.com/Falconiere/toolu-orm/pull/193))
- *(lancedb)* wire optional DuckDB feature ([#191](https://github.com/Falconiere/toolu-orm/pull/191))

#### Other
- decode DuckDB scalar result columns ([#252](https://github.com/Falconiere/toolu-orm/pull/252))
- execute portable writes through a shared session ([#253](https://github.com/Falconiere/toolu-orm/pull/253))
- *(lancedb)* prove missing extension fails startup ([#196](https://github.com/Falconiere/toolu-orm/pull/196))

### `toolu-orm-query`

#### Added
- *(schema)* table-level composite #[foreign_key(...)] on #[table] ([#265](https://github.com/Falconiere/toolu-orm/pull/265))
- *(query)* add explicit key-based MERGE ([#261](https://github.com/Falconiere/toolu-orm/pull/261))
- *(query)* reject unsupported Lance capabilities before execution ([#254](https://github.com/Falconiere/toolu-orm/pull/254))
- *(lancedb)* implement DbConnection for attached sessions ([#251](https://github.com/Falconiere/toolu-orm/pull/251))
- *(lancedb)* bind portable scalar values ([#197](https://github.com/Falconiere/toolu-orm/pull/197))
- *(lancedb)* attach and reopen local namespaces ([#195](https://github.com/Falconiere/toolu-orm/pull/195))
- *(query)* render SQL for session-selected dialect ([#194](https://github.com/Falconiere/toolu-orm/pull/194))
- *(lancedb)* load pinned Lance extension on startup ([#193](https://github.com/Falconiere/toolu-orm/pull/193))
- *(lancedb)* wire optional DuckDB feature ([#191](https://github.com/Falconiere/toolu-orm/pull/191))

#### Fixed
- *(lancedb)* preserve portable DELETE predicates ([#260](https://github.com/Falconiere/toolu-orm/pull/260))

#### Other
- *(lancedb)* verify portable UPDATE execution ([#259](https://github.com/Falconiere/toolu-orm/pull/259))
- *(lancedb)* verify portable INSERT persistence and SELECT ([#257](https://github.com/Falconiere/toolu-orm/pull/257))
- decode DuckDB scalar result columns ([#252](https://github.com/Falconiere/toolu-orm/pull/252))
- execute portable writes through a shared session ([#253](https://github.com/Falconiere/toolu-orm/pull/253))
- *(lancedb)* prove missing extension fails startup ([#196](https://github.com/Falconiere/toolu-orm/pull/196))

### `toolu-orm-macros`

#### Added
- *(schema)* table-level composite #[foreign_key(...)] on #[table] ([#265](https://github.com/Falconiere/toolu-orm/pull/265))
- *(query)* add explicit key-based MERGE ([#261](https://github.com/Falconiere/toolu-orm/pull/261))
- *(query)* reject unsupported Lance capabilities before execution ([#254](https://github.com/Falconiere/toolu-orm/pull/254))
- *(lancedb)* implement DbConnection for attached sessions ([#251](https://github.com/Falconiere/toolu-orm/pull/251))
- *(lancedb)* bind portable scalar values ([#197](https://github.com/Falconiere/toolu-orm/pull/197))
- *(lancedb)* attach and reopen local namespaces ([#195](https://github.com/Falconiere/toolu-orm/pull/195))
- *(query)* render SQL for session-selected dialect ([#194](https://github.com/Falconiere/toolu-orm/pull/194))
- *(lancedb)* load pinned Lance extension on startup ([#193](https://github.com/Falconiere/toolu-orm/pull/193))
- *(lancedb)* wire optional DuckDB feature ([#191](https://github.com/Falconiere/toolu-orm/pull/191))

#### Other
- decode DuckDB scalar result columns ([#252](https://github.com/Falconiere/toolu-orm/pull/252))
- execute portable writes through a shared session ([#253](https://github.com/Falconiere/toolu-orm/pull/253))
- *(lancedb)* prove missing extension fails startup ([#196](https://github.com/Falconiere/toolu-orm/pull/196))

### `toolu-orm-connection`

#### Added
- *(schema)* table-level composite #[foreign_key(...)] on #[table] ([#265](https://github.com/Falconiere/toolu-orm/pull/265))
- *(query)* add explicit key-based MERGE ([#261](https://github.com/Falconiere/toolu-orm/pull/261))
- *(query)* reject unsupported Lance capabilities before execution ([#254](https://github.com/Falconiere/toolu-orm/pull/254))
- *(lancedb)* implement DbConnection for attached sessions ([#251](https://github.com/Falconiere/toolu-orm/pull/251))
- *(lancedb)* bind portable scalar values ([#197](https://github.com/Falconiere/toolu-orm/pull/197))
- *(lancedb)* attach and reopen local namespaces ([#195](https://github.com/Falconiere/toolu-orm/pull/195))
- *(query)* render SQL for session-selected dialect ([#194](https://github.com/Falconiere/toolu-orm/pull/194))
- *(lancedb)* load pinned Lance extension on startup ([#193](https://github.com/Falconiere/toolu-orm/pull/193))
- *(lancedb)* wire optional DuckDB feature ([#191](https://github.com/Falconiere/toolu-orm/pull/191))

#### Fixed
- *(lancedb)* preserve portable DELETE predicates ([#260](https://github.com/Falconiere/toolu-orm/pull/260))

#### Other
- decode DuckDB scalar result columns ([#252](https://github.com/Falconiere/toolu-orm/pull/252))
- execute portable writes through a shared session ([#253](https://github.com/Falconiere/toolu-orm/pull/253))
- *(lancedb)* prove missing extension fails startup ([#196](https://github.com/Falconiere/toolu-orm/pull/196))

### `toolu-orm-sqlite-vec-register`

#### Added
- *(schema)* table-level composite #[foreign_key(...)] on #[table] ([#265](https://github.com/Falconiere/toolu-orm/pull/265))
- *(query)* add explicit key-based MERGE ([#261](https://github.com/Falconiere/toolu-orm/pull/261))
- *(query)* reject unsupported Lance capabilities before execution ([#254](https://github.com/Falconiere/toolu-orm/pull/254))
- *(lancedb)* implement DbConnection for attached sessions ([#251](https://github.com/Falconiere/toolu-orm/pull/251))
- *(lancedb)* bind portable scalar values ([#197](https://github.com/Falconiere/toolu-orm/pull/197))
- *(lancedb)* attach and reopen local namespaces ([#195](https://github.com/Falconiere/toolu-orm/pull/195))
- *(query)* render SQL for session-selected dialect ([#194](https://github.com/Falconiere/toolu-orm/pull/194))
- *(lancedb)* load pinned Lance extension on startup ([#193](https://github.com/Falconiere/toolu-orm/pull/193))
- *(lancedb)* wire optional DuckDB feature ([#191](https://github.com/Falconiere/toolu-orm/pull/191))

#### Other
- decode DuckDB scalar result columns ([#252](https://github.com/Falconiere/toolu-orm/pull/252))
- execute portable writes through a shared session ([#253](https://github.com/Falconiere/toolu-orm/pull/253))
- *(lancedb)* prove missing extension fails startup ([#196](https://github.com/Falconiere/toolu-orm/pull/196))

### `toolu-orm-core`

#### Added
- *(schema)* table-level composite #[foreign_key(...)] on #[table] ([#265](https://github.com/Falconiere/toolu-orm/pull/265))
- *(query)* add explicit key-based MERGE ([#261](https://github.com/Falconiere/toolu-orm/pull/261))
- *(query)* reject unsupported Lance capabilities before execution ([#254](https://github.com/Falconiere/toolu-orm/pull/254))
- *(lancedb)* implement DbConnection for attached sessions ([#251](https://github.com/Falconiere/toolu-orm/pull/251))
- *(lancedb)* bind portable scalar values ([#197](https://github.com/Falconiere/toolu-orm/pull/197))
- *(lancedb)* attach and reopen local namespaces ([#195](https://github.com/Falconiere/toolu-orm/pull/195))
- *(query)* render SQL for session-selected dialect ([#194](https://github.com/Falconiere/toolu-orm/pull/194))
- *(lancedb)* load pinned Lance extension on startup ([#193](https://github.com/Falconiere/toolu-orm/pull/193))
- *(lancedb)* wire optional DuckDB feature ([#191](https://github.com/Falconiere/toolu-orm/pull/191))

#### Other
- decode DuckDB scalar result columns ([#252](https://github.com/Falconiere/toolu-orm/pull/252))
- execute portable writes through a shared session ([#253](https://github.com/Falconiere/toolu-orm/pull/253))
- *(lancedb)* prove missing extension fails startup ([#196](https://github.com/Falconiere/toolu-orm/pull/196))

## [0.11.0](https://github.com/Falconiere/toolu-orm/compare/v0.10.1...v0.11.0) - 2026-09-21

### `toolu-orm-cli`

#### Added
- *(core,macros,connection,cli)* [**breaking**] declare and migrate Postgres row-level security ([#143](https://github.com/Falconiere/toolu-orm/pull/143))

### `toolu-orm`

#### Added
- *(core,macros,connection,cli)* [**breaking**] declare and migrate Postgres row-level security ([#143](https://github.com/Falconiere/toolu-orm/pull/143))

### `toolu-orm-query`

#### Added
- *(core,macros,connection,cli)* [**breaking**] declare and migrate Postgres row-level security ([#143](https://github.com/Falconiere/toolu-orm/pull/143))

### `toolu-orm-macros`

#### Added
- *(core,macros,connection,cli)* [**breaking**] declare and migrate Postgres row-level security ([#143](https://github.com/Falconiere/toolu-orm/pull/143))

### `toolu-orm-connection`

#### Added
- *(core,macros,connection,cli)* [**breaking**] declare and migrate Postgres row-level security ([#143](https://github.com/Falconiere/toolu-orm/pull/143))

### `toolu-orm-sqlite-vec-register`

#### Added
- *(core,macros,connection,cli)* [**breaking**] declare and migrate Postgres row-level security ([#143](https://github.com/Falconiere/toolu-orm/pull/143))

### `toolu-orm-core`

#### Added
- *(core,macros,connection,cli)* [**breaking**] declare and migrate Postgres row-level security ([#143](https://github.com/Falconiere/toolu-orm/pull/143))

### `toolu-orm-query`

#### Added
- *(query)* return updated rows and guard conflict updates ([#141](https://github.com/Falconiere/toolu-orm/pull/141))

### `toolu-orm-query`

#### Added
- *(core,query)* bind Postgres parameters from the column type ([#139](https://github.com/Falconiere/toolu-orm/pull/139))

### `toolu-orm-connection`

#### Added
- *(core,query)* bind Postgres parameters from the column type ([#139](https://github.com/Falconiere/toolu-orm/pull/139))

### `toolu-orm-core`

#### Added
- *(core,query)* bind Postgres parameters from the column type ([#139](https://github.com/Falconiere/toolu-orm/pull/139))

## [0.9.1](https://github.com/Falconiere/toolu-orm/compare/v0.9.0...v0.9.1) - 2026-09-20

### `toolu-orm-cli`

#### Other
- align documentation with the current implementation ([#137](https://github.com/Falconiere/toolu-orm/pull/137))

### `toolu-orm`

#### Other
- align documentation with the current implementation ([#137](https://github.com/Falconiere/toolu-orm/pull/137))

### `toolu-orm-query`

#### Other
- align documentation with the current implementation ([#137](https://github.com/Falconiere/toolu-orm/pull/137))

### `toolu-orm-macros`

#### Other
- align documentation with the current implementation ([#137](https://github.com/Falconiere/toolu-orm/pull/137))

### `toolu-orm-connection`

#### Other
- align documentation with the current implementation ([#137](https://github.com/Falconiere/toolu-orm/pull/137))

### `toolu-orm-sqlite-vec-register`

#### Other
- align documentation with the current implementation ([#137](https://github.com/Falconiere/toolu-orm/pull/137))

### `toolu-orm-core`

#### Other
- align documentation with the current implementation ([#137](https://github.com/Falconiere/toolu-orm/pull/137))

## [0.9.0](https://github.com/Falconiere/toolu-orm/compare/v0.8.1...v0.9.0) - 2026-09-19

### `toolu-orm-query`

#### Fixed
- *(core)* [**breaking**] number a raw fragment's ?N from the fragment's own base ([#131](https://github.com/Falconiere/toolu-orm/pull/131)) ([#135](https://github.com/Falconiere/toolu-orm/pull/135))

### `toolu-orm-core`

#### Fixed
- *(core)* [**breaking**] number a raw fragment's ?N from the fragment's own base ([#131](https://github.com/Falconiere/toolu-orm/pull/131)) ([#135](https://github.com/Falconiere/toolu-orm/pull/135))

## [0.8.1](https://github.com/Falconiere/toolu-orm/compare/v0.8.0...v0.8.1) - 2026-09-19

### `toolu-orm-cli`

#### Other
- *(macros,cli,query,ci)* enforce the 250-line file cap ([#126](https://github.com/Falconiere/toolu-orm/pull/126)) ([#134](https://github.com/Falconiere/toolu-orm/pull/134))

### `toolu-orm-query`

#### Fixed
- *(core,connection,query)* select the FromRow decoder from orm-core's unified features ([#124](https://github.com/Falconiere/toolu-orm/pull/124)) ([#133](https://github.com/Falconiere/toolu-orm/pull/133))

#### Other
- *(macros,cli,query,ci)* enforce the 250-line file cap ([#126](https://github.com/Falconiere/toolu-orm/pull/126)) ([#134](https://github.com/Falconiere/toolu-orm/pull/134))

### `toolu-orm-macros`

#### Other
- *(macros,cli,query,ci)* enforce the 250-line file cap ([#126](https://github.com/Falconiere/toolu-orm/pull/126)) ([#134](https://github.com/Falconiere/toolu-orm/pull/134))

### `toolu-orm-connection`

#### Fixed
- *(core,connection,query)* select the FromRow decoder from orm-core's unified features ([#124](https://github.com/Falconiere/toolu-orm/pull/124)) ([#133](https://github.com/Falconiere/toolu-orm/pull/133))

### `toolu-orm-core`

#### Fixed
- *(core,connection,query)* select the FromRow decoder from orm-core's unified features ([#124](https://github.com/Falconiere/toolu-orm/pull/124)) ([#133](https://github.com/Falconiere/toolu-orm/pull/133))
- *(core,ci)* build the dead query_column test suite and guard unbuilt test files ([#125](https://github.com/Falconiere/toolu-orm/pull/125)) ([#130](https://github.com/Falconiere/toolu-orm/pull/130))

## [0.8.0](https://github.com/Falconiere/toolu-orm/compare/v0.7.0...v0.8.0) - 2026-09-18

### `toolu-orm-cli`

#### Added
- *(core,query)* add DISTINCT, GROUP BY, HAVING and typed aggregate projections ([#109](https://github.com/Falconiere/toolu-orm/pull/109)) ([#123](https://github.com/Falconiere/toolu-orm/pull/123))
- *(core,query)* [**breaking**] table aliases, qualified projections, and expression JOIN predicates ([#111](https://github.com/Falconiere/toolu-orm/pull/111)) ([#121](https://github.com/Falconiere/toolu-orm/pull/121))

### `toolu-orm`

#### Added
- *(core,query)* add DISTINCT, GROUP BY, HAVING and typed aggregate projections ([#109](https://github.com/Falconiere/toolu-orm/pull/109)) ([#123](https://github.com/Falconiere/toolu-orm/pull/123))
- *(core,query)* [**breaking**] table aliases, qualified projections, and expression JOIN predicates ([#111](https://github.com/Falconiere/toolu-orm/pull/111)) ([#121](https://github.com/Falconiere/toolu-orm/pull/121))

### `toolu-orm-query`

#### Added
- *(core,query)* reuse one bound parameter across repeated predicates ([#116](https://github.com/Falconiere/toolu-orm/pull/116)) ([#129](https://github.com/Falconiere/toolu-orm/pull/129))
- *(core,query)* compose INSERT … SELECT and database-qualified table references ([#114](https://github.com/Falconiere/toolu-orm/pull/114)) ([#128](https://github.com/Falconiere/toolu-orm/pull/128))
- *(core,query)* [**breaking**] compose CTEs, set operations, subqueries and table-valued sources ([#110](https://github.com/Falconiere/toolu-orm/pull/110)) ([#127](https://github.com/Falconiere/toolu-orm/pull/127))
- *(core,query)* add DISTINCT, GROUP BY, HAVING and typed aggregate projections ([#109](https://github.com/Falconiere/toolu-orm/pull/109)) ([#123](https://github.com/Falconiere/toolu-orm/pull/123))
- *(query,core)* compose SQLite upserts, expression values and RETURNING ([#108](https://github.com/Falconiere/toolu-orm/pull/108)) ([#122](https://github.com/Falconiere/toolu-orm/pull/122))
- *(core,query)* [**breaking**] table aliases, qualified projections, and expression JOIN predicates ([#111](https://github.com/Falconiere/toolu-orm/pull/111)) ([#121](https://github.com/Falconiere/toolu-orm/pull/121))
- *(core,query)* compose scalar expressions and LIKE ESCAPE ([#112](https://github.com/Falconiere/toolu-orm/pull/112)) ([#120](https://github.com/Falconiere/toolu-orm/pull/120))

### `toolu-orm-macros`

#### Added
- *(core,query)* add DISTINCT, GROUP BY, HAVING and typed aggregate projections ([#109](https://github.com/Falconiere/toolu-orm/pull/109)) ([#123](https://github.com/Falconiere/toolu-orm/pull/123))
- *(core,query)* [**breaking**] table aliases, qualified projections, and expression JOIN predicates ([#111](https://github.com/Falconiere/toolu-orm/pull/111)) ([#121](https://github.com/Falconiere/toolu-orm/pull/121))

### `toolu-orm-connection`

#### Added
- *(core,query)* add DISTINCT, GROUP BY, HAVING and typed aggregate projections ([#109](https://github.com/Falconiere/toolu-orm/pull/109)) ([#123](https://github.com/Falconiere/toolu-orm/pull/123))
- *(core,query)* [**breaking**] table aliases, qualified projections, and expression JOIN predicates ([#111](https://github.com/Falconiere/toolu-orm/pull/111)) ([#121](https://github.com/Falconiere/toolu-orm/pull/121))
- *(connection)* expose typed SQLite maintenance operations ([#115](https://github.com/Falconiere/toolu-orm/pull/115)) ([#119](https://github.com/Falconiere/toolu-orm/pull/119))

### `toolu-orm-sqlite-vec-register`

#### Added
- *(core,query)* add DISTINCT, GROUP BY, HAVING and typed aggregate projections ([#109](https://github.com/Falconiere/toolu-orm/pull/109)) ([#123](https://github.com/Falconiere/toolu-orm/pull/123))
- *(core,query)* [**breaking**] table aliases, qualified projections, and expression JOIN predicates ([#111](https://github.com/Falconiere/toolu-orm/pull/111)) ([#121](https://github.com/Falconiere/toolu-orm/pull/121))

### `toolu-orm-core`

#### Added
- *(core,query)* reuse one bound parameter across repeated predicates ([#116](https://github.com/Falconiere/toolu-orm/pull/116)) ([#129](https://github.com/Falconiere/toolu-orm/pull/129))
- *(core,query)* compose INSERT … SELECT and database-qualified table references ([#114](https://github.com/Falconiere/toolu-orm/pull/114)) ([#128](https://github.com/Falconiere/toolu-orm/pull/128))
- *(core,query)* [**breaking**] compose CTEs, set operations, subqueries and table-valued sources ([#110](https://github.com/Falconiere/toolu-orm/pull/110)) ([#127](https://github.com/Falconiere/toolu-orm/pull/127))
- *(core,query)* add DISTINCT, GROUP BY, HAVING and typed aggregate projections ([#109](https://github.com/Falconiere/toolu-orm/pull/109)) ([#123](https://github.com/Falconiere/toolu-orm/pull/123))
- *(query,core)* compose SQLite upserts, expression values and RETURNING ([#108](https://github.com/Falconiere/toolu-orm/pull/108)) ([#122](https://github.com/Falconiere/toolu-orm/pull/122))
- *(core,query)* [**breaking**] table aliases, qualified projections, and expression JOIN predicates ([#111](https://github.com/Falconiere/toolu-orm/pull/111)) ([#121](https://github.com/Falconiere/toolu-orm/pull/121))
- *(core,query)* compose scalar expressions and LIKE ESCAPE ([#112](https://github.com/Falconiere/toolu-orm/pull/112)) ([#120](https://github.com/Falconiere/toolu-orm/pull/120))

#### Fixed
- *(core)* number Expr::raw placeholders after prior params in a tree ([#113](https://github.com/Falconiere/toolu-orm/pull/113)) ([#117](https://github.com/Falconiere/toolu-orm/pull/117))

## [0.7.0](https://github.com/Falconiere/toolu-orm/compare/v0.6.0...v0.7.0) - 2026-09-17

### `toolu-orm-cli`

#### Added
- *(core,macros)* manage FTS5 external-content synchronization triggers ([#84](https://github.com/Falconiere/toolu-orm/pull/84)) ([#104](https://github.com/Falconiere/toolu-orm/pull/104))

#### Fixed
- *(cli)* validate applied migration history before skipping entries ([#86](https://github.com/Falconiere/toolu-orm/pull/86)) ([#99](https://github.com/Falconiere/toolu-orm/pull/99))
- *(core,cli)* rebuild SQLite tables without cascade-deleting child rows ([#85](https://github.com/Falconiere/toolu-orm/pull/85)) ([#97](https://github.com/Falconiere/toolu-orm/pull/97))

### `toolu-orm`

#### Other
- no facade-level changes; this release re-exports `toolu-orm-core`, `toolu-orm-macros`, `toolu-orm-query` and `toolu-orm-connection` 0.7.0

### `toolu-orm-query`

#### Fixed
- *(query)* emit valid SQLite SQL for offset without limit ([#92](https://github.com/Falconiere/toolu-orm/pull/92)) ([#100](https://github.com/Falconiere/toolu-orm/pull/100))
- *(query)* support binary columns in relational projections ([#93](https://github.com/Falconiere/toolu-orm/pull/93)) ([#95](https://github.com/Falconiere/toolu-orm/pull/95))
- *(query)* bound fetch_one and fetch_optional to one row ([#87](https://github.com/Falconiere/toolu-orm/pull/87)) ([#94](https://github.com/Falconiere/toolu-orm/pull/94))

#### Other
- *(query,connection)* reuse prepared statements in rusqlite adapters ([#88](https://github.com/Falconiere/toolu-orm/pull/88)) ([#102](https://github.com/Falconiere/toolu-orm/pull/102))

### `toolu-orm-macros`

#### Added
- *(core,macros)* manage FTS5 external-content synchronization triggers ([#84](https://github.com/Falconiere/toolu-orm/pull/84)) ([#104](https://github.com/Falconiere/toolu-orm/pull/104))

### `toolu-orm-connection`

#### Added
- *(core,macros)* manage FTS5 external-content synchronization triggers ([#84](https://github.com/Falconiere/toolu-orm/pull/84)) ([#104](https://github.com/Falconiere/toolu-orm/pull/104))
- *(connection)* add configurable Postgres pool checkout timeout ([#91](https://github.com/Falconiere/toolu-orm/pull/91)) ([#96](https://github.com/Falconiere/toolu-orm/pull/96))

#### Fixed
- *(connection)* admit one rusqlite async operation at a time ([#90](https://github.com/Falconiere/toolu-orm/pull/90)) ([#105](https://github.com/Falconiere/toolu-orm/pull/105))

#### Other
- *(query,connection)* reuse prepared statements in rusqlite adapters ([#88](https://github.com/Falconiere/toolu-orm/pull/88)) ([#102](https://github.com/Falconiere/toolu-orm/pull/102))
- *(connection)* reuse deadpool prepared statements for pooled Postgres queries ([#89](https://github.com/Falconiere/toolu-orm/pull/89)) ([#101](https://github.com/Falconiere/toolu-orm/pull/101))

### `toolu-orm-sqlite-vec-register`

#### Other
- no changes to this crate; the workspace releases every crate in lockstep on one version

### `toolu-orm-core`

#### Added
- *(core,macros)* manage FTS5 external-content synchronization triggers ([#84](https://github.com/Falconiere/toolu-orm/pull/84)) ([#104](https://github.com/Falconiere/toolu-orm/pull/104))

#### Fixed
- *(core,cli)* rebuild SQLite tables without cascade-deleting child rows ([#85](https://github.com/Falconiere/toolu-orm/pull/85)) ([#97](https://github.com/Falconiere/toolu-orm/pull/97))

## [0.6.0](https://github.com/Falconiere/toolu-orm/compare/v0.5.0...v0.6.0) - 2026-09-12

### `toolu-orm-cli`

#### Added
- *(schema)* composite primary key and AUTOINCREMENT ([#65](https://github.com/Falconiere/toolu-orm/pull/65)) ([#82](https://github.com/Falconiere/toolu-orm/pull/82))

### `toolu-orm-macros`

#### Added
- *(schema)* composite primary key and AUTOINCREMENT ([#65](https://github.com/Falconiere/toolu-orm/pull/65)) ([#82](https://github.com/Falconiere/toolu-orm/pull/82))
- *(schema)* allow DESC columns on indexes ([#70](https://github.com/Falconiere/toolu-orm/pull/70)) ([#80](https://github.com/Falconiere/toolu-orm/pull/80))

### `toolu-orm-connection`

#### Added
- *(schema)* composite primary key and AUTOINCREMENT ([#65](https://github.com/Falconiere/toolu-orm/pull/65)) ([#82](https://github.com/Falconiere/toolu-orm/pull/82))

### `toolu-orm-core`

#### Added
- *(schema)* composite primary key and AUTOINCREMENT ([#65](https://github.com/Falconiere/toolu-orm/pull/65)) ([#82](https://github.com/Falconiere/toolu-orm/pull/82))
- *(schema)* allow DESC columns on indexes ([#70](https://github.com/Falconiere/toolu-orm/pull/70)) ([#80](https://github.com/Falconiere/toolu-orm/pull/80))

### `toolu-orm-macros`

#### Added
- *(core,macros)* add partial index where clauses ([#67](https://github.com/Falconiere/toolu-orm/pull/67)) ([#78](https://github.com/Falconiere/toolu-orm/pull/78))
- *(macros)* add #[column(check = "...")] for raw CHECKs ([#66](https://github.com/Falconiere/toolu-orm/pull/66)) ([#75](https://github.com/Falconiere/toolu-orm/pull/75))

### `toolu-orm-core`

#### Added
- *(core,macros)* add partial index where clauses ([#67](https://github.com/Falconiere/toolu-orm/pull/67)) ([#78](https://github.com/Falconiere/toolu-orm/pull/78))

## [0.4.3](https://github.com/Falconiere/toolu-orm/compare/v0.4.2...v0.4.3) - 2025-09-12

### `toolu-orm-cli`

#### Fixed
- *(cli)* apply migration chunks with execute_batch ([#64](https://github.com/Falconiere/toolu-orm/pull/64)) ([#73](https://github.com/Falconiere/toolu-orm/pull/73))

### `toolu-orm-macros`

#### Fixed
- *(macros)* emit docs on generated public table items ([#69](https://github.com/Falconiere/toolu-orm/pull/69)) ([#72](https://github.com/Falconiere/toolu-orm/pull/72))

## [0.4.2](https://github.com/Falconiere/toolu-orm/compare/v0.4.1...v0.4.2) - 2026-09-12

### `toolu-orm-cli`

#### Fixed
- *(deps)* route every tokio pin through the workspace and narrow it to what each crate calls ([#68](https://github.com/Falconiere/toolu-orm/pull/68))

### `toolu-orm-query`

#### Fixed
- *(deps)* route every tokio pin through the workspace and narrow it to what each crate calls ([#68](https://github.com/Falconiere/toolu-orm/pull/68))

### `toolu-orm-connection`

#### Fixed
- *(deps)* route every tokio pin through the workspace and narrow it to what each crate calls ([#68](https://github.com/Falconiere/toolu-orm/pull/68))

## [0.4.1](https://github.com/Falconiere/toolu-orm/compare/v0.4.0...v0.4.1) - 2026-09-10

### `toolu-orm-cli`

#### Fixed
- *(deps)* route every libsql pin through the workspace dependency

### `toolu-orm-query`

#### Fixed
- *(deps)* route the tokio-postgres and postgres-types pins through the workspace
- *(deps)* route every libsql pin through the workspace dependency

### `toolu-orm-macros`

#### Fixed
- *(deps)* route every libsql pin through the workspace dependency

### `toolu-orm-connection`

#### Fixed
- *(deps)* route every libsql pin through the workspace dependency

#### Other
- *(deps)* explain why the libsql feature set is split between root and orm-connection

### `toolu-orm-core`

#### Fixed
- *(deps)* route the tokio-postgres and postgres-types pins through the workspace
- *(deps)* route every libsql pin through the workspace dependency

## [0.4.0](https://github.com/Falconiere/toolu-orm/compare/v0.3.0...v0.4.0) - 2026-09-10

### `toolu-orm-cli`

#### Other
- update Cargo.toml dependencies

### `toolu-orm-query`

#### Fixed
- *(core,query)* [**breaking**] bump rusqlite to 0.40 and route both crates through the workspace pin

### `toolu-orm-macros`

#### Other
- update Cargo.toml dependencies

### `toolu-orm-connection`

#### Other
- update Cargo.toml dependencies

### `toolu-orm-sqlite-vec-register`

#### Other
- update Cargo.toml dependencies

### `toolu-orm-core`

#### Fixed
- *(core,query)* [**breaking**] bump rusqlite to 0.40 and route both crates through the workspace pin

## [0.3.0](https://github.com/Falconiere/toolu-orm/compare/v0.2.0...v0.3.0) - 2026-09-10

### `toolu-orm-cli`

#### Added
- *(cli,query)* blocking migrate/status and RusqliteConnection Executor ([#47](https://github.com/Falconiere/toolu-orm/pull/47))
- *(cli)* embedded mark_applied / get_status ([#43](https://github.com/Falconiere/toolu-orm/pull/43))
- *(cli)* map a driver's `no such module: …` into `MigrateError::MissingExtension` ([#35](https://github.com/Falconiere/toolu-orm/pull/35))

#### Fixed
- *(cli)* [**breaking**] mark `MigrateError` non_exhaustive ([#50](https://github.com/Falconiere/toolu-orm/pull/50))

#### Breaking
- *(cli)* added `MigrateError::MissingExtension`

### `toolu-orm`

#### Added
- *(core)* rebuild FTS5 from external content on shape change ([#49](https://github.com/Falconiere/toolu-orm/pull/49))
- *(cli,query)* blocking migrate/status and RusqliteConnection Executor ([#47](https://github.com/Falconiere/toolu-orm/pull/47))
- *(cli)* embedded mark_applied / get_status ([#43](https://github.com/Falconiere/toolu-orm/pull/43))
- *(core)* model sqlite-vec vec0 virtual tables and Vector columns ([#35](https://github.com/Falconiere/toolu-orm/pull/35))

#### Other
- *(connection)* live sqlite-vec vec0 DDL and KNN ([#44](https://github.com/Falconiere/toolu-orm/pull/44))

### `toolu-orm-query`

#### Added
- *(core)* add Postgres pgvector distance query surface ([#48](https://github.com/Falconiere/toolu-orm/pull/48))
- *(cli,query)* blocking migrate/status and RusqliteConnection Executor ([#47](https://github.com/Falconiere/toolu-orm/pull/47))
- *(core)* add Postgres FTS @@ / ts_rank query surface ([#45](https://github.com/Falconiere/toolu-orm/pull/45))
- *(query)* add vec0 KNN form (MATCH + k + distance) ([#36](https://github.com/Falconiere/toolu-orm/pull/36))
- *(core)* add FTS5 MATCH and bm25 query surface ([#34](https://github.com/Falconiere/toolu-orm/pull/34))

#### Other
- *(connection)* live sqlite-vec vec0 DDL and KNN ([#44](https://github.com/Falconiere/toolu-orm/pull/44))

### `toolu-orm-macros`

#### Added
- *(core)* model sqlite-vec vec0 virtual tables and Vector columns ([#35](https://github.com/Falconiere/toolu-orm/pull/35))

### `toolu-orm-connection`

#### Other
- *(connection)* live sqlite-vec vec0 DDL and KNN ([#44](https://github.com/Falconiere/toolu-orm/pull/44))

### `toolu-orm-core`

#### Added
- *(core)* rebuild FTS5 from external content on shape change ([#49](https://github.com/Falconiere/toolu-orm/pull/49))
- *(core)* add Postgres pgvector distance query surface ([#48](https://github.com/Falconiere/toolu-orm/pull/48))
- *(core)* add Postgres FTS @@ / ts_rank query surface ([#45](https://github.com/Falconiere/toolu-orm/pull/45))
- *(core)* model sqlite-vec vec0 virtual tables and Vector columns ([#35](https://github.com/Falconiere/toolu-orm/pull/35))
- *(core)* add FTS5 MATCH and bm25 query surface ([#34](https://github.com/Falconiere/toolu-orm/pull/34))

#### Fixed
- *(core)* [**breaking**] mark public schema/error enums non_exhaustive (`DbCoreError`, `Operation`, `ColumnChange`, `ColumnType`, `VectorElement`, `TableKind`) ([#50](https://github.com/Falconiere/toolu-orm/pull/50))

#### Breaking
- *(core)* added `Operation::RecreateFts5FromContent`, `ColumnType::Vector`, and several `DbCoreError` variants (downstream exhaustive matches must add arms or a wildcard)

## [0.2.0](https://github.com/Falconiere/toolu-orm/compare/v0.1.2...v0.2.0) - 2026-09-08

### `toolu-orm-cli`

#### Added
- *(core)* model virtual tables with TableKind and FTS5 builders ([#28](https://github.com/Falconiere/toolu-orm/pull/28))
- *(connection)* add a blocking DbConnection trait for rusqlite ([#29](https://github.com/Falconiere/toolu-orm/pull/29))
- *(cli)* apply migrations embedded in the binary with include_str! ([#30](https://github.com/Falconiere/toolu-orm/pull/30))
- *(cli)* baseline an existing database with mark_applied ([#25](https://github.com/Falconiere/toolu-orm/pull/25))

#### Fixed
- *(macros)* make #[derive(FromRow)] follow the active driver set ([#31](https://github.com/Falconiere/toolu-orm/pull/31))
- *(macros)* emit absolute, consumer-resolved crate paths ([#26](https://github.com/Falconiere/toolu-orm/pull/26))

### `toolu-orm`

#### Added
- *(core)* model virtual tables with TableKind and FTS5 builders ([#28](https://github.com/Falconiere/toolu-orm/pull/28))
- *(connection)* add a blocking DbConnection trait for rusqlite ([#29](https://github.com/Falconiere/toolu-orm/pull/29))
- *(cli)* apply migrations embedded in the binary with include_str! ([#30](https://github.com/Falconiere/toolu-orm/pull/30))
- *(cli)* baseline an existing database with mark_applied ([#25](https://github.com/Falconiere/toolu-orm/pull/25))

#### Fixed
- *(macros)* make #[derive(FromRow)] follow the active driver set ([#31](https://github.com/Falconiere/toolu-orm/pull/31))
- *(macros)* emit absolute, consumer-resolved crate paths ([#26](https://github.com/Falconiere/toolu-orm/pull/26))

### `toolu-orm-query`

#### Added
- *(core)* model virtual tables with TableKind and FTS5 builders ([#28](https://github.com/Falconiere/toolu-orm/pull/28))
- *(connection)* add a blocking DbConnection trait for rusqlite ([#29](https://github.com/Falconiere/toolu-orm/pull/29))
- *(cli)* apply migrations embedded in the binary with include_str! ([#30](https://github.com/Falconiere/toolu-orm/pull/30))
- *(cli)* baseline an existing database with mark_applied ([#25](https://github.com/Falconiere/toolu-orm/pull/25))

#### Fixed
- *(macros)* make #[derive(FromRow)] follow the active driver set ([#31](https://github.com/Falconiere/toolu-orm/pull/31))
- *(macros)* emit absolute, consumer-resolved crate paths ([#26](https://github.com/Falconiere/toolu-orm/pull/26))

### `toolu-orm-macros`

#### Added
- *(core)* model virtual tables with TableKind and FTS5 builders ([#28](https://github.com/Falconiere/toolu-orm/pull/28))
- *(connection)* add a blocking DbConnection trait for rusqlite ([#29](https://github.com/Falconiere/toolu-orm/pull/29))
- *(cli)* apply migrations embedded in the binary with include_str! ([#30](https://github.com/Falconiere/toolu-orm/pull/30))
- *(cli)* baseline an existing database with mark_applied ([#25](https://github.com/Falconiere/toolu-orm/pull/25))

#### Fixed
- *(macros)* make #[derive(FromRow)] follow the active driver set ([#31](https://github.com/Falconiere/toolu-orm/pull/31))
- *(macros)* emit absolute, consumer-resolved crate paths ([#26](https://github.com/Falconiere/toolu-orm/pull/26))

### `toolu-orm-connection`

#### Added
- *(core)* model virtual tables with TableKind and FTS5 builders ([#28](https://github.com/Falconiere/toolu-orm/pull/28))
- *(connection)* add a blocking DbConnection trait for rusqlite ([#29](https://github.com/Falconiere/toolu-orm/pull/29))
- *(cli)* apply migrations embedded in the binary with include_str! ([#30](https://github.com/Falconiere/toolu-orm/pull/30))
- *(cli)* baseline an existing database with mark_applied ([#25](https://github.com/Falconiere/toolu-orm/pull/25))
- *(connection)* adopt a pre-configured rusqlite connection ([#24](https://github.com/Falconiere/toolu-orm/pull/24))

#### Fixed
- *(macros)* make #[derive(FromRow)] follow the active driver set ([#31](https://github.com/Falconiere/toolu-orm/pull/31))
- *(macros)* emit absolute, consumer-resolved crate paths ([#26](https://github.com/Falconiere/toolu-orm/pull/26))

### `toolu-orm-core`

#### Added
- *(core)* model virtual tables with TableKind and FTS5 builders ([#28](https://github.com/Falconiere/toolu-orm/pull/28))
- *(connection)* add a blocking DbConnection trait for rusqlite ([#29](https://github.com/Falconiere/toolu-orm/pull/29))
- *(cli)* apply migrations embedded in the binary with include_str! ([#30](https://github.com/Falconiere/toolu-orm/pull/30))
- *(cli)* baseline an existing database with mark_applied ([#25](https://github.com/Falconiere/toolu-orm/pull/25))

#### Fixed
- *(macros)* make #[derive(FromRow)] follow the active driver set ([#31](https://github.com/Falconiere/toolu-orm/pull/31))
- *(macros)* emit absolute, consumer-resolved crate paths ([#26](https://github.com/Falconiere/toolu-orm/pull/26))

#### Added
- *(orm-cli)* `migrate::run_migrate_embedded` applies migrations from a
  compile-time `&[EmbeddedMigration]` — SQL baked in with `include_str!` —
  so a single-binary distribution needs no migrations directory on the target
  machine ([#16](https://github.com/Falconiere/toolu-orm/issues/16)). It shares
  the hash check, transaction boundary and rollback with `run_migrate`, so the
  two sources are interchangeable; a repeated name is rejected with the new
  `MigrateError::DuplicateMigration`, and `EmbeddedMigration::verify_hash`
  checks a list without a database.
- *(orm-cli)* `migrate::mark_applied` and `migrate::mark_applied_through` record
  journal entries as applied without executing their SQL, so a database whose
  schema was built by a previous migration system can adopt toolu-orm without
  re-running every migration ([#14](https://github.com/Falconiere/toolu-orm/issues/14)).
  Hashes come from `_journal.json`, a name absent from the journal is rejected
  with the new `MigrateError::NotInJournal`, and already-recorded names are
  skipped.
- *(core)* `toolu_orm_core::serde` and `toolu_orm_core::serde_json` re-exports,
  so generated view structs and `Relational` impls reach serde without the
  consumer depending on it.
- *(ci)* `scripts/check-derive-matrix.sh` compiles `#[derive(FromRow)]` against
  all eight driver combinations. The four CI lanes give `toolu-orm-core` only
  four of them, so half of `impl_derived_from_row!`'s definitions were
  unreachable from the gate; a typo in one would have shipped silently
  ([#17](https://github.com/Falconiere/toolu-orm/issues/17)).

#### Fixed
- *(macros)* `#[derive(FromRow)]` expands to the trait shape `toolu-orm-core`
  actually compiled, so it works on every driver combination — including all
  three single-driver builds, which previously failed to compile and forced a
  hand-written `FromRow` for every row struct
  ([#17](https://github.com/Falconiere/toolu-orm/issues/17)). The derive emits
  one decoder per driver and hands them to the new
  `toolu_orm_core::impl_derived_from_row!`, whose eight definitions are
  `#[cfg]`-gated on `toolu-orm-core`'s own features; a `macro_rules!`
  definition is compiled with its defining crate's features, so this needs no
  build script and no feature flags on the consumer. libsql and rusqlite now
  get real decoders, retiring the `from_libsql_row` stub that returned
  `"<Type> is only decoded from Postgres rows"`, and `#[from_row(with = "…")]`
  applies on every driver rather than Postgres alone.
- *(macros)* the proc macros emit absolute paths resolved from the consuming
  crate's `Cargo.toml` (`proc-macro-crate`): `::toolu_orm::core::…` when
  `toolu-orm` is the dependency, `::toolu_orm_core::…` when the crates are
  named directly, honouring a Cargo rename. `#[table]`, `#[view]`,
  `#[derive(FromRow)]`, `#[derive(Relational)]` and `#[derive(ColumnEnum)]` now
  all compile with `toolu-orm` as the only dependency — previously the
  companion column module failed with `error[E0433]: cannot find module or
  crate toolu_orm_core`, which no import could fix ([#15]).
- *(macros)* `#[derive(ColumnEnum)]` reads `rename_all` even when another serde
  option precedes it, so `#[serde(crate = "…", rename_all = "…")]` renames
  variants as written.

#### Changed
- `toolu_orm::prelude` is now a convenience rather than a requirement; it keeps
  exporting the macros, `toolu_orm_core`, `toolu_orm_query` and the active
  driver crate. The README and the docs site no longer ask facade users to add
  `toolu-orm-core` as a second dependency.

[#15]: https://github.com/Falconiere/toolu-orm/issues/15

## [0.1.2](https://github.com/Falconiere/toolu-orm/compare/v0.1.1...v0.1.2) - 2026-09-07

### `toolu-orm-cli`

#### Fixed
- *(ci)* keep the Pages scopes out of the pull-request build

#### Other
- link the facade macro-path caveat to issue #15
- put the README quickstart on the facade it now installs
- correct the facade install section in the README
- fix the README quickstart and the FromRow/Executor description
- mdBook documentation site with GitHub Pages deploy

### `toolu-orm`

#### Fixed
- *(ci)* keep the Pages scopes out of the pull-request build

#### Other
- link the facade macro-path caveat to issue #15
- put the README quickstart on the facade it now installs
- correct the facade install section in the README
- fix the README quickstart and the FromRow/Executor description
- mdBook documentation site with GitHub Pages deploy

### `toolu-orm-query`

#### Fixed
- *(ci)* keep the Pages scopes out of the pull-request build

#### Other
- link the facade macro-path caveat to issue #15
- put the README quickstart on the facade it now installs
- correct the facade install section in the README
- fix the README quickstart and the FromRow/Executor description
- mdBook documentation site with GitHub Pages deploy

### `toolu-orm-macros`

#### Fixed
- *(ci)* keep the Pages scopes out of the pull-request build

#### Other
- link the facade macro-path caveat to issue #15
- put the README quickstart on the facade it now installs
- correct the facade install section in the README
- fix the README quickstart and the FromRow/Executor description
- mdBook documentation site with GitHub Pages deploy

### `toolu-orm-connection`

#### Fixed
- *(ci)* keep the Pages scopes out of the pull-request build

#### Other
- link the facade macro-path caveat to issue #15
- put the README quickstart on the facade it now installs
- correct the facade install section in the README
- fix the README quickstart and the FromRow/Executor description
- mdBook documentation site with GitHub Pages deploy

### `toolu-orm-core`

#### Fixed
- *(ci)* keep the Pages scopes out of the pull-request build

#### Other
- link the facade macro-path caveat to issue #15
- put the README quickstart on the facade it now installs
- correct the facade install section in the README
- fix the README quickstart and the FromRow/Executor description
- mdBook documentation site with GitHub Pages deploy

## [0.1.1](https://github.com/Falconiere/toolu-orm/compare/v0.1.0...v0.1.1) - 2026-09-07

### `toolu-orm-cli`

#### Added
- add the toolu-orm facade crate

### `toolu-orm`

#### Added
- add the toolu-orm facade crate
- extract toolu-orm from yamless-orm

#### Other
- *(orm)* apply rustfmt to the facade crate
- scenario pages and testing guide
- rewrite README as a full project guide

### `toolu-orm-query`

#### Added
- add the toolu-orm facade crate

### `toolu-orm-macros`

#### Added
- add the toolu-orm facade crate

### `toolu-orm-connection`

#### Added
- add the toolu-orm facade crate

### `toolu-orm-core`

#### Added
- add the toolu-orm facade crate

## [0.1.0](https://github.com/Falconiere/toolu-orm/releases/tag/v0.1.0) - 2026-09-07

### `toolu-orm-cli`

#### Added
- extract toolu-orm from yamless-orm

#### Fixed
- address PR #4 review feedback and the CI docs check
- *(cli)* skip comment-only chunks when applying a migration

#### Other
- correct scenario pages, module docs, and the stale expr.rs reference
- cover empty not_in on libsql and Postgres and ON DELETE CASCADE on Postgres
- scenario pages and testing guide
- *(cli)* migration loop, failure modes, and Postgres loop
- rewrite README as a full project guide
- automate crates.io releases with release-plz

### `toolu-orm-connection`

#### Added
- extract toolu-orm from yamless-orm

#### Other
- scenario pages and testing guide
- *(connection)* rusqlite lane and live Postgres suites
- rewrite README as a full project guide
- automate crates.io releases with release-plz

### `toolu-orm-query`

#### Added
- extract toolu-orm from yamless-orm

#### Fixed
- address PR #4 review feedback and the CI docs check

#### Other
- cover empty not_in on libsql and Postgres and ON DELETE CASCADE on Postgres
- scenario pages and testing guide
- *(query)* revive libsql suites and add per-driver scenario suites
- rewrite README as a full project guide
- automate crates.io releases with release-plz

### `toolu-orm-macros`

#### Added
- extract toolu-orm from yamless-orm

#### Other
- scenario pages and testing guide
- *(macros)* trybuild compile-fail cases
- rewrite README as a full project guide
- automate crates.io releases with release-plz

### `toolu-orm-core`

#### Added
- extract toolu-orm from yamless-orm

#### Fixed
- *(core)* render empty in_list as a constant instead of IN ()
- *(core)* render foreign keys on non-strict tables

#### Other
- correct scenario pages, module docs, and the stale expr.rs reference
- scenario pages and testing guide
- *(core)* expr offsets, legacy snapshot, rename resolver
- rewrite README as a full project guide
- automate crates.io releases with release-plz
