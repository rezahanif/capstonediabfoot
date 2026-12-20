# DiabFoot Live Code Guide

> Generated after renewing the `codebase-memory-mcp` index on **2026-12-20** (`branch: experiment/ui-redesign`, commit `1c45d0c4`, **3,172 nodes / 10,149 edges**; previously indexed `2026-10-26T14:37:32Z` with 1,879 nodes / 6,212 edges).

This document explains every **live (non-dead)** source module across the Android app (`app/src/main/java/com/project/insole/`) and the Go cloud backend (`cloud/`). Items confirmed dead or unwired scaffolds are listed briefly at the end under [Excluded Dead / Unwired Code](#excluded-dead--unwired-code).

---

## 1. App Entry Points & Dependency Injection

- [`InsoleApp.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/InsoleApp.kt) — Hilt `@HiltAndroidApp` Application entry point.
- [`MainActivity.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/MainActivity.kt) — Single-activity Compose host. Manages navigation between auth, pairing, and main tabs, plus runtime BLE permission checks (`onCreate`, `onRequestPermissionsResult`).
- [`core/di/AppModule.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/di/AppModule.kt) — Hilt `@Provides` bindings for `InsoleBleManager`, `BleConnectionManager`, `InsoleNotificationManager`, `InsoleDatabase` (including non-destructive Room migrations), and all Room DAOs.
- [`core/di/RepositoryModule.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/di/RepositoryModule.kt) — Hilt `@Binds` wiring for `SensorRepository`, `ThresholdsConfigRepository`, and `YesterdayMetricsReloader`.

---

## 2. Core Layer (`core/`)

### 2.1 BLE (`core/ble/`)
- [`InsoleUUIDs.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/InsoleUUIDs.kt) — BLE service and characteristic UUID constants (left/right insole).
- [`InsoleBleManager.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/InsoleBleManager.kt) — Low-level Android `BluetoothGattCallback` wrapper for scanning, connecting, service discovery, serialized CCCD descriptor writes, MTU negotiation, and characteristic notifications. *(Note: `bondDevice` and `setOnCharacteristicChangedListener` are unused helpers.)*
- [`BleConnectionManager.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleConnectionManager.kt) — Higher-level dual-insole connection coordinator, persistence of saved device addresses, and reconnection scheduling. *(Note: `clearSavedDevice` and `disconnectDevice` have no active callers.)*
- [`BLEReconnectionPolicy.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BLEReconnectionPolicy.kt) & [`ReconnectPolicy.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/ReconnectPolicy.kt) — Backoff and retry policies for dropped BLE connections.
- [`BleDeviceState.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/model/BleDeviceState.kt) — Sealed state model (`Disconnected`, `Connecting`, `Connected`, `Discovering`, `Error`).
- [`BleViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleViewModel.kt) — ViewModel exposing scan results, connection states, and pairing actions to Compose screens.
- [`BleDevicePairingScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleDevicePairingScreen.kt) — Compose UI for scanning and pairing left/right insoles.

### 2.2 Local Database (`core/database/`)
- [`InsoleDatabase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/InsoleDatabase.kt) — Room database definition (versioned with explicit non-destructive `Migration`s).
- Entities: [`StepEntity.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/StepEntity.kt), [`HourlyStepEntity.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/HourlyStepEntity.kt), [`DailyFootMetricEntity.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/DailyFootMetricEntity.kt), [`NotificationEntity.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/NotificationEntity.kt).
- DAOs: [`StepDao.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/StepDao.kt), [`HourlyStepDao.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/HourlyStepDao.kt), [`DailyFootMetricDao.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/DailyFootMetricDao.kt), [`NotificationDao.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/NotificationDao.kt).

### 2.3 Networking (`core/network/`)
- [`ApiConfig.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/ApiConfig.kt) — Base URL and endpoint configuration for the Go cloud API.
- [`InsoleApiClient.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/InsoleApiClient.kt) — HTTP client wrapper with auth headers and error handling.
- [`InsoleAuthService.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/InsoleAuthService.kt) — Email login/register, Google login, and `/v1/me` session endpoints.
- [`SessionManager.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/SessionManager.kt) — Persists JWT token and user identity. *(Note: `getRole()` is currently unused.)*

### 2.4 Notifications, UI Components & Theme
- [`InsoleNotificationManager.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/notifications/InsoleNotificationManager.kt) — Android notification channel setup and posting. *(Note: `cancelNotification` / `cancelAllNotifications` are currently unused.)*
- [`InsoleToast.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/presentation/components/InsoleToast.kt) — Shared toast/banner UI component.
- Theme tokens: [`DashboardTheme.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/DashboardTheme.kt) (`DashboardColors` locked design tokens), [`AuthColors.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/AuthColors.kt), [`Theme.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/Theme.kt), [`Type.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/Type.kt).

---

## 3. Features Layer (`features/`)

### 3.1 Auth (`features/auth/`)
- Data: [`RemoteDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/data/RemoteDataSource.kt) — Bridges auth operations to `InsoleAuthService`.
- Domain: [`AuthUseCases.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/domain/AuthUseCases.kt) (`LoginUseCase`, `LogoutUseCase` — *`CheckSessionUseCase` is unused*), [`SignUpUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/domain/SignUpUseCase.kt).
- Presentation: [`AuthViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/AuthViewModel.kt), [`LandingScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/screens/LandingScreen.kt), [`LoginScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/screens/LoginScreen.kt), [`SignUpScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/screens/SignUpScreen.kt).

### 3.2 Main Shell (`features/main/`)
- [`MainScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/main/presentation/MainScreen.kt) — Hosts the bottom-navigated patient app tabs (Dashboard, Monitor, Trends, Alerts, Settings).
- [`SausageBottomNav.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/main/presentation/components/SausageBottomNav.kt) — Custom pill-shaped bottom navigation bar.

### 3.3 Sensor Pipeline (`features/sensor/`)
- **Data:**
  - [`BleSensorDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/BleSensorDataSource.kt) — Central BLE ingestion pipeline: parses packets once, drives `StepCounterService`, enforces stall watchdogs, tracks wear time, and flushes daily summaries into Room (`daily_foot_metrics`) under `packetMutex`.
  - [`CloudUploadRemoteSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/CloudUploadRemoteSource.kt) — Posts daily envelopes to the Go backend upload endpoint.
  - [`SensorRepositoryImpl.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/repository/SensorRepositoryImpl.kt) — Implements `SensorRepository` over `BleSensorDataSource`, Room DAOs, and cloud sources.
- **Domain Models (pure Kotlin):**
  - [`SensorPacket.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorPacket.kt) & [`SensorPacketParser.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorPacketParser.kt) — Version-detects legacy 8-field CSV, v2 11-field stream CSV, and `T,<temp>[,<bat>]` slow lines, with zero-IMU and `-999` temperature sentinel guards.
  - [`SensorUnitsProfile.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorUnitsProfile.kt) — Runtime auto-detection normalizing MPU-6050 m/s² & rad/s into canonical g & deg/s.
  - [`WalkingFSM.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/WalkingFSM.kt), [`WalkState.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/WalkState.kt), [`DualFootStepCounter.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/DualFootStepCounter.kt) — Dual-foot walking state machine and step counter. *(Note: `DualFootStepCounter.processBleString` is unused; production uses parsed packets.)*
  - [`WearGating.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/WearGating.kt), [`PlantarZone.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/PlantarZone.kt), [`SensorConstants.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorConstants.kt), [`InsoleSensorData.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/InsoleSensorData.kt), [`ClinicalScoringVariables.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/ClinicalScoringVariables.kt), [`Clock.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/Clock.kt), [`export/CloudDataContract.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/export/CloudDataContract.kt).
- **Domain Repository, Services & Use Cases:**
  - [`SensorRepository.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/repository/SensorRepository.kt)
  - [`StepCounterService.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/service/StepCounterService.kt) — Wraps `DualFootStepCounter` and routes `onStreamStalled` / step updates.
  - [`DataExportManager.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/service/DataExportManager.kt) — Exports `DATA_CONTRACT` JSON envelopes and clinical CSV reports for Settings share sheet. *(Note: `exportTodayJson` has no callers.)*
  - [`AnalyzePressureThresholdUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/AnalyzePressureThresholdUseCase.kt), [`GenerateCloudPayloadUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/GenerateCloudPayloadUseCase.kt), [`MapPressureToGridUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/MapPressureToGridUseCase.kt), [`ProcessStepCountUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/ProcessStepCountUseCase.kt), [`SyncCloudDataUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/SyncCloudDataUseCase.kt). *(Note: `ProcessStepCountUseCase.getTotalSteps` is unused.)*
- **Presentation:**
  - [`SensorViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/SensorViewModel.kt)
  - [`MonitoringScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/screens/MonitoringScreen.kt)
  - Components: [`PlantarPressureCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/PlantarPressureCard.kt), [`SessionTimerSection.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/SessionTimerSection.kt), [`StepsMetricCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/StepsMetricCard.kt), [`TempAsymmetryCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/TempAsymmetryCard.kt).

### 3.4 Tracking Dashboard (`features/tracking/`)
- [`DashboardScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/screens/DashboardScreen.kt)
- Components: [`DashboardTopBar.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/DashboardTopBar.kt), [`GreetingSection.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/GreetingSection.kt), [`InsoleBatteryCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/InsoleBatteryCard.kt) *(note: TD-13 — no battery hardware yet)*, [`SyncDataButton.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/SyncDataButton.kt), [`SystemStatusCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/SystemStatusCard.kt), [`TemperatureMetricCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/TemperatureMetricCard.kt).

### 3.5 Trends (`features/trends/`)
- [`TrendsViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/trends/presentation/TrendsViewModel.kt) — Reads persisted `DailyFootMetricEntity` history from `SensorRepository` to compute calm qualitative thermal balance and daily wear-time adherence.
- [`TrendsScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/trends/presentation/components/TrendsScreen.kt) — 7-day status dots & wear-time UI.

### 3.6 Notifications & Prompt Rule Engine (`features/notifications/`)
- Data: [`NotificationDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/NotificationDataSource.kt), [`ThresholdsConfigLocalDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/ThresholdsConfigLocalDataSource.kt), [`ThresholdsConfigRemoteDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/ThresholdsConfigRemoteDataSource.kt), [`ThresholdsConfigRepositoryImpl.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/ThresholdsConfigRepositoryImpl.kt).
- Domain: [`PromptRuleEngine.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/domain/PromptRuleEngine.kt) (pure Kotlin, `Clock`-injected persistence/cooldown/no-data evaluator), [`ThresholdsConfig.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/domain/ThresholdsConfig.kt), [`ThresholdsConfigRepository.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/domain/ThresholdsConfigRepository.kt).
- Presentation: [`NotificationsViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/presentation/NotificationsViewModel.kt), [`NotificationsScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/presentation/NotificationsScreen.kt).

### 3.7 Diagnostics & Clinical Seeder (`features/diagnostics/`)
- Data: [`DiagnosticsDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/data/DiagnosticsDataSource.kt) — Aggregates real-time hardware telemetry (raw °C, ΔT, kPa, RSSI dBm, protocol info) for clinician inspection.
- Domain: [`DiagnosticsUseCases.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/domain/DiagnosticsUseCases.kt) (`GenerateDiagnosticReportUseCase`).
- Presentation: [`DiagnosticsViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/DiagnosticsViewModel.kt), [`DiagnosticsScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/DiagnosticsScreen.kt).
- Seeder (debug/demo helper): [`ClinicalScenarioSeeder.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/seeder/ClinicalScenarioSeeder.kt), [`ClinicalScenarioSeederCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/seeder/ClinicalScenarioSeederCard.kt), [`ClinicalSeederViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/seeder/ClinicalSeederViewModel.kt). *(Unused helpers: `getTodayDate`, `getYesterdayRecord`, `clearStatusMessage`.)*

### 3.8 Settings (`features/settings/`)
- Data: [`DoctorPairingRemoteSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/data/DoctorPairingRemoteSource.kt), [`DoctorPairingStore.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/data/DoctorPairingStore.kt).
- Presentation: [`SettingsViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/presentation/SettingsViewModel.kt), [`SettingsScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/presentation/SettingsScreen.kt).

---

## 4. Cloud Backend (`cloud/`)

All 7 Go files and the SQL schema are **100% live** (no dead functions found):

- [`cloud/server/main.go`](file:///Users/reza/capstonediabfoot/cloud/server/main.go) — HTTP server entry point, route wiring, and `getenv`.
- [`cloud/server/auth.go`](file:///Users/reza/capstonediabfoot/cloud/server/auth.go) — Email/password & Google login/register, JWT middleware (`auth`, `role`, `userIDFrom`, `roleFrom`), `/v1/me`, and JSON helpers (`writeJSON`, `decodeJSON`, `notFoundOr`).
- [`cloud/server/cors.go`](file:///Users/reza/capstonediabfoot/cloud/server/cors.go) — `corsMiddleware` and `webOrigin`.
- [`cloud/server/config.go`](file:///Users/reza/capstonediabfoot/cloud/server/config.go) — `GET /v1/config/thresholds` handler (`handleThresholdsConfig`).
- [`cloud/server/pairing.go`](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go) — Patient/doctor pairing code generation, linking, unlinking, status, and doctor patient-list/uploads handlers.
- [`cloud/server/uploads.go`](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go) — Storage-only daily envelope upload handler (`handleUpload`).
- [`cloud/server/db.go`](file:///Users/reza/capstonediabfoot/cloud/server/db.go) — PostgreSQL `pgx` wrapper (`NewDB`, `Close`, user auth, pairing, upload, and doctor query methods).
- [`cloud/schema.sql`](file:///Users/reza/capstonediabfoot/cloud/schema.sql) — PostgreSQL DDL schema including `create_patient_profile`.

---

## Excluded Dead / Unwired Code

For transparency, these files/classes were verified to have **zero active production callers** in `app/src/main/` and are therefore omitted from the live-code walkthrough above:

| File / Symbol | Status | Notes |
|---|---|---|
| `core/ble/permission/BlePermissionManager.kt` | Dead | Zero references in `app/src/`. Permissions are handled inline in `MainActivity.kt`. |
| `core/ble/security/BleSecurityHandler.kt` | Dead | Zero references in `app/src/`. |
| `features/trends/data/TrendsDataSource.kt` | Dead | Zero references in `app/src/`. Replaced by Room-backed `DailyFootMetricEntity` in `TrendsViewModel`. |
| `features/trends/domain/TrendsUseCases.kt` (`DetectTrendUseCase`) | Dead | Zero references in `app/src/`. |
| `features/notifications/domain/NotificationUseCases.kt` (`SortNotificationsByTimeUseCase`, `MarkNotificationAsReadUseCase`) | Dead | Zero references in `app/src/`. |
| `features/auth/domain/AuthUseCases.kt` (`CheckSessionUseCase`) | Dead | Zero references in `app/src/`. |
| `core/security/EncryptionManager.kt` | Deliberate unwired scaffold | Only used by `EncryptionManagerTest.kt` and commented code in `SupabaseDataSource.kt` (see `TECH_DEBT.md` TD-4). |
| `core/network/SupabaseClient.kt` | Deliberate unwired scaffold | Only injected into `SupabaseDataSource.kt`; `initialize()` has 0 callers (see TD-4). |
| `features/sensor/data/datasource/SupabaseDataSource.kt` | Legacy / mostly dead | Only `fetchSensorHistory` is forwarded from `SensorRepositoryImpl`; `pushThresholdAlert` and `uploadEncryptedCsv` have 0 callers. |
