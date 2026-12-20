# DiabFoot Code Guide — Index

> Master index for the per-directory live-code documentation, generated after renewing the `codebase-memory-mcp` index (`2026-12-20`) and removing confirmed dead files and unused helper methods (`./gradlew testDebugUnitTest` passed).

---

## Directory Guides

| Guide | Scope | Files Documented |
|---|---|---|
| [core.md](file:///Users/reza/capstonediabfoot/docs/code-guide/core.md) | `InsoleApp.kt`, `MainActivity.kt`, and `core/` (`ble`, `database`, `di`, `network`, `notifications`, `presentation`, `security`, `theme`) | 33 Kotlin files |
| [features-sensor.md](file:///Users/reza/capstonediabfoot/docs/code-guide/features-sensor.md) | `features/sensor/` (`data`, `domain`, `presentation`) — BLE ingestion, packet parsing, unit normalization, `WalkingFSM`, pressure heatmap, cloud payload export | 31 Kotlin files |
| [features-other.md](file:///Users/reza/capstonediabfoot/docs/code-guide/features-other.md) | `features/{auth,main,tracking,trends,notifications,diagnostics,settings}/` — UI shells, `PromptRuleEngine`, `ThresholdsConfig`, Room-backed trends, clinician diagnostics, doctor pairing | 39 Kotlin files |
| [cloud.md](file:///Users/reza/capstonediabfoot/docs/code-guide/cloud.md) | `cloud/server/` (Go HTTP API) and `cloud/schema.sql` (PostgreSQL DDL) — storage-only backend | 8 files |

For a single-page overview instead of per-folder guides, see [LIVE_CODE_GUIDE.md](file:///Users/reza/capstonediabfoot/docs/LIVE_CODE_GUIDE.md).

---

## Dead Code Cleanup Summary (Completed 2026-12-20)

### Deleted files & dead classes
- `core/ble/permission/BlePermissionManager.kt` *(deleted)*
- `core/ble/security/BleSecurityHandler.kt` *(deleted)*
- `features/trends/data/TrendsDataSource.kt` *(deleted)*
- `features/trends/domain/TrendsUseCases.kt` *(deleted)*
- `features/auth/domain/AuthUseCases.kt` — removed `CheckSessionUseCase` *(kept `LoginUseCase`, `LogoutUseCase`)*
- `features/notifications/domain/NotificationUseCases.kt` — removed `FilterNotificationsByTypeUseCase`, `SortNotificationsByTimeUseCase`, `MarkNotificationAsReadUseCase` *(kept `NotificationSummary`)*

### Removed unused helper methods in live classes
- `InsoleBleManager.kt`: `bondDevice`, `setOnCharacteristicChangedListener`
- `BleConnectionManager.kt`: `clearSavedDevice`, `disconnectDevice`
- `SessionManager.kt`: `getRole`
- `InsoleNotificationManager.kt`: `cancelNotification`, `cancelAllNotifications`
- `DualFootStepCounter.kt`: `processBleString`
- `DataExportManager.kt`: `exportTodayJson`
- `ProcessStepCountUseCase.kt`: `getTotalSteps`
- `ClinicalScenarioSeeder.kt`: `getTodayDate`, `getYesterdayRecord`
- `ClinicalSeederViewModel.kt`: `clearStatusMessage`

### Deliberately kept unwired scaffolds (per [TECH_DEBT.md](file:///Users/reza/capstonediabfoot/docs/TECH_DEBT.md) TD-4)
- `core/security/EncryptionManager.kt` — unit-tested only (`EncryptionManagerTest.kt`)
- `core/network/SupabaseClient.kt` — `initialize()` unused
- `features/sensor/data/datasource/SupabaseDataSource.kt` — legacy placeholder (`fetchSensorHistory` still forwarded by `SensorRepositoryImpl`)

---

## Verification

- `./gradlew testDebugUnitTest`: **BUILD SUCCESSFUL** (39s, 33 tasks)
- Cloud backend: verified 100% live (`cloud/server/` + `cloud/schema.sql`)
- Minor discrepancies spotted during doc review (documented inside each guide, not modified):
  - `core/ble/BLEReconnectionPolicy.kt` is empty.
  - `AnalyzePressureThresholdUseCase.kt`: KDoc says 3-evaluation gate, code uses `REQUIRED_CONSECUTIVE_EVALUATIONS = 1`.
  - `GenerateCloudPayloadUseCase.kt`: uses `>= 200f` kPa for `HIGH_PRESSURE` vs `SensorConstants.PRESSURE_THRESHOLD_WARNING = 2000`.
  - `BleSensorDataSource.kt`: duplicate `lastRightPacketMs = 0L` in `resetSessionStats()`.
