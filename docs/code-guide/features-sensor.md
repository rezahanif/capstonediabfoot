# `features/sensor` Code Guide

This guide documents every live Kotlin file in [`app/src/main/java/com/project/insole/features/sensor/`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/), organized by Clean Architecture layer (`data`, `domain`, `presentation`), along with the end-to-end telemetry data flow.

> **Cleanup Note:** The dead helpers `DualFootStepCounter.processBleString`, `DataExportManager.exportTodayJson`, and `ProcessStepCountUseCase.getTotalSteps` have been removed.
>
> **Legacy Scaffold Note (TD-4):** [`SupabaseDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/SupabaseDataSource.kt) is a legacy stub — all its methods are no-ops. Real cloud uploads go through [`CloudUploadRemoteSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/CloudUploadRemoteSource.kt).

---

## End-to-End Data Flow

```mermaid
flowchart TD
    BLE["InsoleBleManager.telemetryFlow<br/>(raw UTF-8 CSV bytes, left/right)"]
    DS["BleSensorDataSource<br/>(packetMutex serialized)"]
    PARSER["SensorPacketParser.parseBatch()<br/>(v2 11-field, v1 8-field, T heartbeat)"]
    UNITS["SensorUnitDetector / SensorUnitsProfile<br/>(median gravity auto-detect → g, deg/s)"]
    WEAR["WearGating<br/>(clean on-body & active stance filters)"]
    USECASE_STEP["ProcessStepCountUseCase"]
    SVC["StepCounterService<br/>(Room StepDao + HourlyStepDao)"]
    DUAL["DualFootStepCounter<br/>(leftFSM + rightFSM)"]
    FSM["WalkingFSM<br/>(EMA + IMU/FSR fusion)"]
    ROOM["Room DailyFootMetricDao<br/>(60s watchdog flush + midnight rollover)"]
    REPO["SensorRepositoryImpl"]
    VM["SensorViewModel"]
    GRID["MapPressureToGridUseCase<br/>(5×10 grid)"]
    ALERT["AnalyzePressureThresholdUseCase<br/>(latch + cooldown notifications)"]
    UI["MonitoringScreen<br/>PlantarPressureCard · TempAsymmetryCard · SessionTimerSection"]
    EXPORT["GenerateCloudPayloadUseCase<br/>→ DataExportManager (JSON/CSV share)<br/>→ SyncCloudDataUseCase → CloudUploadRemoteSource"]

    BLE --> DS
    DS --> PARSER
    PARSER -->|"isTemperatureOnly"| DS
    PARSER -->|"imuValid = true"| UNITS
    UNITS --> WEAR
    WEAR --> ROOM
    UNITS -->|"imuValid = true"| USECASE_STEP
    USECASE_STEP --> SVC
    SVC --> DUAL
    DUAL --> FSM
    DS --> REPO
    REPO --> VM
    VM --> GRID
    VM --> ALERT
    VM --> UI
    ROOM --> EXPORT
    SVC -->|"StepDao / HourlyStepDao"| EXPORT
```

### Pipeline Walkthrough

1. **BLE Ingestion (`BleSensorDataSource`):** Subscribes to `InsoleBleManager.telemetryFlow`. Every incoming packet is processed under `packetMutex` on `Dispatchers.IO` so packet ingestion, the stall watchdog, midnight rollover, `totalStepsFlow` re-aggregation, and `resetSessionStats()` never race.
2. **Parsing (`SensorPacketParser.parseBatch`):** Splits newline-delimited batches and parses each line into a `SensorPacket`. Rejects malformed lines, negative pressures, `NaN`/`Infinity`, and out-of-range temperatures (including the `-999` NTC fault sentinel). Marks `imuValid = false` for all-zero IMU lines.
   - **Temperature-only heartbeats (`T,tempC[,batteryPercent]`):** Update `latestLeftTempC`/`latestRightTempC`, session peaks, `latestBatteryPercent` (TD-13), and daily thermal accumulators, then `continue` without touching the FSM or stall watchdog (so a 1/min heartbeat never masks a stalled stream).
3. **Unit Normalization (`SensorUnitDetector` / `SensorUnitsProfile`):** Runs only when `imuValid == true`. Inspects the gravity magnitude median of the first 5 valid packets (`tolerance = 0.15f`) and locks the session profile to `MPU6050_G_DEGS` (≈ 1 g) or `MPU6050_MS2_RADS` (≈ 9.81 m/s²). All downstream code receives canonical **g** and **deg/s**.
4. **Step Counting (`ProcessStepCountUseCase` → `StepCounterService` → `DualFootStepCounter` → `WalkingFSM`):**
   - Invoked only when `normalizedPacket.imuValid == true` (prevents phantom steps from absent MPU packets).
   - Each foot runs an independent `WalkingFSM` backed by a monotonic `Clock` (`android.os.SystemClock.elapsedRealtime()`).
   - When `pressuresKpa` is non-empty, `WalkingFSM` fuses FSR unweighting (swing) and touchdown (stance) with IMU motion energy; otherwise it falls back to pure IMU thresholding.
   - Whenever `totalSteps` increases, `StepCounterService` emits on `totalStepsFlow`, increments `HourlyStepDao.addSteps(...)` atomically, and debounces a write to `StepDao` (`2000 ms`).
5. **Wear Gating & Room Accumulation (`WearGating` → `BleSensorDataSource`):**
   - Tracks both raw daily metrics and clean (wear-gated, skin-temp `27.0–38.5 °C`, active-stance) accumulators.
   - Tracks 2-day consecutive thermal asymmetry (`≥ 2.2 °C`, Armstrong/IWGDF criteria) against yesterday's baseline loaded from Room, and emits `ClinicalScoringVariables` on `clinicalScoringFlow`.
   - The `stallWatchdog()` coroutine ticks every `1000 ms`: marks a foot stalled after `STALE_PACKET_TIMEOUT_MS = 2000 ms` (forwarding `onStreamStalled` to the FSM while preserving step counts), accumulates wear/clean-wear seconds, handles midnight rollover, and flushes to `DailyFootMetricDao` every 60 ticks (`60 s`).
6. **Repository & ViewModel (`SensorRepositoryImpl` → `SensorViewModel`):**
   - `BleSensorDataSource.aggregateSensorData()` combines the latest per-foot packets, heartbeat-preferred temperatures, `StepCounterService` counts/state, and `latestBatteryPercent ?: 0` into `InsoleSensorData`.
   - `SensorViewModel` maps per-zone pressures through `MapPressureToGridUseCase`, runs `AnalyzePressureThresholdUseCase` (triggering heads-up alerts with a `15_000 ms` notification cooldown), and emits `SensorUiState`.
7. **UI (`MonitoringScreen` & Components):** Combines `SensorViewModel.sensorState` with `core.ble.BleViewModel.bleState` to drive `SessionTimerSection`, `PlantarPressureCard`, `TempAsymmetryCard`, and `SingleFootTempCard`.
8. **Export & Cloud Sync (`GenerateCloudPayloadUseCase`, `DataExportManager`, `SyncCloudDataUseCase`):** Reads persisted Room history (`DailyFootMetricDao`, `StepDao`, `HourlyStepDao`) to produce `DATA_CONTRACT.md` v1.0 JSON envelopes for either local Android Sharesheet export (JSON/CSV via `DataExportManager`) or idempotent upload via `CloudUploadRemoteSource` (`POST /v1/uploads`).

---

## `data/`

### `data/datasource/`

| File | Role | Status |
|---|---|---|
| [`BleSensorDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/BleSensorDataSource.kt) | Singleton source of truth for parsed BLE telemetry, stall watchdog, wear-gated clinical accumulators, and Room flushing (TD-7). | Live |
| [`CloudUploadRemoteSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/CloudUploadRemoteSource.kt) | Idempotent upload client posting JSON envelopes to `POST /v1/uploads`. | Live |
| [`SupabaseDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/SupabaseDataSource.kt) | Legacy Supabase persistence/upload scaffold. | **Unwired stub (TD-4)** |

#### [`BleSensorDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/BleSensorDataSource.kt)
- `@Singleton`, implements `YesterdayMetricsReloader` (allowing the diagnostics seeder to call `reloadYesterdayMetrics()`).
- **Exposed Flows:** `sensorDataFlow`, `rawLeftDataFlow`, `rawRightDataFlow`, `hourlyStepsFlow`, and `clinicalScoringFlow` (`StateFlow<ClinicalScoringVariables>`).
- **Constants:** `STALE_PACKET_TIMEOUT_MS = 2000L`, `STALL_WATCHDOG_INTERVAL_MS = 1000L`.
- **Concurrency:** `packetMutex` guards all mutable packet/peak/accumulator/watchdog state and serializes calls into `StepCounterService` and `SensorUnitDetector`.
- **Persistence:** On `init`, loads today's `DailyFootMetricEntity` (plus yesterday's baseline) and calls `dailyFootMetricDao.deleteOldMetrics(62)`. Flushes every 60 watchdog ticks, on midnight rollover, and in `resetSessionStats()`.
- **Minor quirk:** `resetSessionStats()` contains a duplicate `lastRightPacketMs = 0L` assignment ([lines 442–444](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/BleSensorDataSource.kt#L442-L444)).
- **Aggregation rules (`aggregateSensorData()`):**
  - Prefers heartbeat temperature (`latestLeftTempC` / `latestRightTempC`) over legacy inline stream temperature (`0f` = no reading).
  - Averages temperature by dividing by `2f` only when both feet are `> 0f`.
  - Sets `batteryLevel = latestBatteryPercent ?: 0` (`0` signals missing battery hardware per TD-13).

#### [`CloudUploadRemoteSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/CloudUploadRemoteSource.kt)
- Ensures an active session via `InsoleAuthService.ensureSession()`, sends `payloadJson` with an `Idempotency-Key` header via `InsoleApiClient.post("/v1/uploads", ...)`, and parses `{ stored, deduplicated }` into `CloudUploadResponse`.

#### [`SupabaseDataSource.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/datasource/SupabaseDataSource.kt)
- **TD-4 Legacy Scaffold:** Still injected into `SensorRepositoryImpl` to satisfy `uploadSensorData` and `fetchSensorHistory` on the `SensorRepository` interface, but every method is a stub:
  - `uploadSensorData`, `pushThresholdAlert`, `uploadEncryptedCsv` → no-op, return `Result.success(Unit)` (commented-out CSV/AES-256 code in `uploadEncryptedCsv`).
  - `fetchSensorHistory` → no-op, returns `Result.success(emptyList())`.
- Do not assume Supabase calls persist or fetch real data.

---

### `data/repository/`

#### [`SensorRepositoryImpl.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/data/repository/SensorRepositoryImpl.kt)
- Implements `SensorRepository`.
- Delegates telemetry, raw strings, hourly steps, `clinicalScoringFlow`, and `resetSessionStats()` to `BleSensorDataSource`.
- Combines `bleManager.leftDeviceState` and `bleManager.rightDeviceState` into a single `BleDeviceState` with precedence: `Connected` (if either foot is connected) > `Connecting` > `Discovering` > `Error` > `Disconnected`.
- Delegates daily metric queries directly to `DailyFootMetricDao`.
- Delegates `uploadSensorData` and `fetchSensorHistory` to the unwired `SupabaseDataSource` stub (TD-4).

---

## `domain/`

### `domain/model/`

| File | Summary |
|---|---|
| [`ClinicalScoringVariables.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/ClinicalScoringVariables.kt) | Clean, wear-gated clinical scoring snapshot + `RiskLevel` (`LOW`/`MEDIUM`/`HIGH`) and `calculateRisk(thermalExceed, pressureExceed)` truth table. |
| [`Clock.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/Clock.kt) | `Clock` interface, monotonic `SystemClock` (`android.os.SystemClock.elapsedRealtime()`), and deterministic `FakeClock` for unit tests. |
| [`DualFootStepCounter.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/DualFootStepCounter.kt) | Holds `leftFSM` + `rightFSM`; exposes `totalSteps`, `leftSteps`, `rightSteps`, `dominantState` (`WALKING > TRANSITION > STANDING`), `combinedAccelMag(leftPresent, rightPresent)`, `reset()`, and `setInitialSteps(...)`. Dead helper `processBleString` removed. |
| [`InsoleSensorData.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/InsoleSensorData.kt) | Consolidated domain snapshot emitted to repository/ViewModel: pressures, temperatures, peaks, step counts, `walkState`, `combinedAccelMag`, `batteryLevel`, `timestamp`, and per-foot `leftZonePressuresKpa`/`rightZonePressuresKpa`. |
| [`PlantarZone.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/PlantarZone.kt) | `PlantarZone` enum (`HALLUX`, `MTH1`, `MTH2`, `MTH4`, `HEEL`) and `FSR_ZONE_ORDER` defining the v2 CSV wire order (`p1..p5`). Notes that the NTC sensor sits at the midfoot (no arch FSR). |
| [`SensorConstants.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorConstants.kt) | Shared clinical & FSM thresholds: pressure (`2000` warning / `2500` critical kPa, ref `60.0f` kg), thermal (`2.2f °C` diff, physiological bounds `27.0f–38.5f °C`), wear gating (`5.0f` / `20.0f` kPa, `3` active sensors), and IMU step thresholds (in g). |
| [`SensorPacket.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorPacket.kt) | Raw-unit parsed packet model supporting v2 stream, legacy v1 stream, and `"T,"` heartbeat. Companion `fromBleString()` delegates to `SensorPacketParser.parse()`. |
| [`SensorPacketParser.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorPacketParser.kt) | Stateless strict CSV parser (`parse`, `parseBatch`) for 3 line formats: v2 (`>= 11` fields: 6 IMU + 5 FSR kPa), legacy v1 (`>= 8` fields: 6 IMU + 1 FSR + inline temp), and heartbeat (`"T,<tempC>[,<batteryPercent>]"`). Enforces `TEMP_MIN_C = -5f..TEMP_MAX_C = 55f` (rejecting `-999`), battery `0..100`, non-negative pressures, and `isImuAllZero` → `imuValid = false`. |
| [`SensorUnitsProfile.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/SensorUnitsProfile.kt) | `SensorUnitsProfile` enum (`MPU6050_G_DEGS`, `MPU6050_MS2_RADS`) plus `SensorUnitDetector` (median of first `5` valid packets, `tolerance = 0.15f`) that auto-detects and locks unit conversion to canonical `g` and `deg/s`. Constants: `G_TO_MS2 = 9.80665f`, `RAD_TO_DEG = 57.29577951f`. |
| [`WalkingFSM.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/WalkingFSM.kt) | Per-foot EMA (`alpha = 0.2f`) + state machine (`STANDING` / `TRANSITION` / `WALKING`) with FSR+IMU biomechanical fusion (`FSR_SWING_THRESHOLD_KPA = 40f`, `FSR_STANCE_THRESHOLD_KPA = 60f`, `STEP_REFRACTORY_PERIOD_MS = 400L`) and pure IMU fallback when `pressuresKpa` is empty. Exit gates: `100 ms` confirm, `TRANSITION_TIMEOUT_MS = 2000L`, `1500 ms` standing timeout. Counts steps during both `WALKING` and `TRANSITION` (TD-1). `onStreamStalled()` clears motion state while preserving `stepCount`. |
| [`WalkState.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/WalkState.kt) | `enum class WalkState { STANDING, TRANSITION, WALKING }`. |
| [`WearGating.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/WearGating.kt) | Pure Kotlin wear-discrimination helpers: `isCleanOnBody(packet, walkState)`, `isPhysiologicalSkinTemp(tempC)` (`27.0–38.5 °C`, rejecting `-999f`), and `isActiveStance(packet, walkState)`. |

**Key notes on `Clock.kt` and `ClinicalScoringVariables.kt`:**
- `SystemClock` imports `android.os.SystemClock` inside `domain/model/Clock.kt` (minor Android dependency in the otherwise pure Kotlin domain layer).
- `ClinicalScoringVariables.calculateRisk(thermalExceed, pressureExceed)` maps `(1, 1)` → `(HIGH, true)` (Valid Swell), `(1, 0)` → `(HIGH, false)` (Sustained Hotspot), `(0, 1)` → `(MEDIUM, false)` (Mechanical Overload), and `(0, 0)` → `(LOW, false)`.

---

### `domain/model/export/`

#### [`CloudDataContract.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/model/export/CloudDataContract.kt)
Kotlin schema models matching `cloud/DATA_CONTRACT.md` v1.0:
- `UploadEnvelope` (`schemaVersion = "1.0"`, `patientId`, `deviceId`, `calibrationVersion = "none"`, `generatedAt`, `batch`)
- `DailyBatch` (`period`, `wearMinutes`, `dailyActivity`, `temperature`, `episodes`, `promptLog`, `riskLevel`, `isValidSwell`)
- `BatchPeriod`, `BatchDailyActivity`, `TemperatureBlock`, `SiteTemperature` (`siteId = "MIDFOOT"`), `ClinicalEpisode`, `PromptLogItem`

---

### `domain/repository/`

#### [`SensorRepository.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/repository/SensorRepository.kt)
Domain boundary interface implemented by `SensorRepositoryImpl`. Exposes real-time telemetry flows, raw string flows, hourly steps, connection state, `disconnect()`, `resetSessionStats()`, legacy remote methods (`uploadSensorData`, `fetchSensorHistory`), Room `DailyFootMetricEntity` queries, and `getClinicalScoringVariablesFlow()`.

---

### `domain/service/`

#### [`StepCounterService.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/service/StepCounterService.kt)
- `@Singleton` managing `DualFootStepCounter` persistence across restarts and day changes.
- On `init`: restores today's `StepEntity` (preserving `leftCount`/`rightCount` split), prunes old data (`62` days daily, `8` days hourly), observes `HourlyStepDao`, and runs a 1-second day-change watchdog.
- `processPacket(packet, isLeft)`: runs `checkDailyReset()`, feeds `DualFootStepCounter`, and when `totalSteps` increases updates `totalStepsFlow`, calls `hourlyStepDao.addSteps(...)` (atomic UPDATE/INSERT), and debounces `stepDao.insertOrUpdateSteps(...)` by `2000 ms`.
- `onStreamStalled(isLeft)`: forwards stall signals from `BleSensorDataSource` to the matching foot's FSM.
- `reset()` / `resetForDate(dateStr)`: resets FSMs, flows, pending save job, and writes a zeroed `StepEntity`.

#### [`DataExportManager.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/service/DataExportManager.kt)
- `@Singleton` handling local export and sharing via Android `FileProvider` + `Intent.ACTION_SEND`. Dead helper `exportTodayJson` has been removed.
- `exportWeeklyJson()`: generates 7-day `UploadEnvelope` JSON array via `GenerateCloudPayloadUseCase`.
- `exportWeeklyClinicalCsv()`: builds a 7-day tabular CSV from `DailyFootMetricDao` and `StepDao` with clinical status (`NO_DATA`, `ATTENTION_ELEVATED_ASYMMETRY` ≥ `2.2f`, `MILD_WARMTH` ≥ `1.5f`, `BALANCED`).
- `shareExport(context, content, filename, mimeType, chooserTitle)`: writes to `cacheDir/exports/<filename>` and launches the Android Sharesheet using authority `${context.packageName}.provider`.

---

### `domain/usecase/`

| File | Summary |
|---|---|
| [`AnalyzePressureThresholdUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/AnalyzePressureThresholdUseCase.kt) | Evaluates left/right pressure (`PRESSURE_THRESHOLD_WARNING = 2000`, `CRITICAL = 2500`) and thermal asymmetry (`TEMPERATURE_DIFF_WARNING = 2.2f °C`) with a `10_000 ms` alert latch. **Doc/code mismatch:** KDoc says "3-evaluation persistence gate", but `REQUIRED_CONSECUTIVE_EVALUATIONS = 1` in code (pressure fires on 1 evaluation; thermal asymmetry requires 2 consecutive evaluations). |
| [`GenerateCloudPayloadUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/GenerateCloudPayloadUseCase.kt) | Builds `UploadEnvelope`s from Room (`DailyFootMetricDao`, `StepDao`, `HourlyStepDao`) for a single date or 7-day window and serializes deterministically to `DATA_CONTRACT.md` JSON (`envelopeToJson`, `envelopesToJson`). Uses clean thermal averages/wear minutes when available. **Threshold note:** emits `HIGH_PRESSURE` episodes at `>= 200f` kPa (versus `SensorConstants.PRESSURE_THRESHOLD_WARNING = 2000` kPa total load). |
| [`MapPressureToGridUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/MapPressureToGridUseCase.kt) | Pure Kotlin mapper converting 5-zone `pressuresKpa` (`FSR_ZONE_ORDER`) to a row-major `5×10` (`50`-cell) generic-foot grid (`y=0` hallux cols 0–2, `y=1` MTH1/MTH2/MTH4, `y=2` arch zeros, `y=3–4` heel). Legacy 1-entry input fills all 50 cells uniformly; empty input yields zeros. |
| [`ProcessStepCountUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/ProcessStepCountUseCase.kt) | Thin domain wrapper delegating `invoke(packet, isLeft)` to `StepCounterService.processPacket(packet, isLeft)`. Dead helper `getTotalSteps` removed. |
| [`SyncCloudDataUseCase.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/domain/usecase/SyncCloudDataUseCase.kt) | Generates today's (or specified date's) daily JSON envelope (compact, `indent = false`), generates a UUID-based `Idempotency-Key`, and uploads via `CloudUploadRemoteSource.uploadBatch`. |

---

## `presentation/`

### [`SensorViewModel.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/SensorViewModel.kt)
- `@HiltViewModel` exposing `sensorState: StateFlow<SensorUiState>`.
- Holds `PressureMapState` (`leftGrid`, `rightGrid`, `isZoned`, `leftZonePressures`, `rightZonePressures`).
- Observes `sensorDataFlow`, `rawLeftDataFlow`, `rawRightDataFlow`, and `getConnectionState()`.
- Manages a 1-second session duration timer (`startSessionTimer` / `stopSessionTimer`) tied to `BleDeviceState.Connected`. On disconnect, resets `AnalyzePressureThresholdUseCase` and clears live UI metrics (honest empty state).
- In `updateSensorState()`: evaluates `AnalyzePressureThresholdUseCase`, posts Android notifications via `InsoleNotificationManager` with a `15_000 ms` per-category cooldown (`NOTIFY_COOLDOWN_MS`), and computes both per-foot `5×10` grids via `MapPressureToGridUseCase`.
- Public actions: `endSession()` (disconnects + stops timer) and `refreshData()` (runs `SyncCloudDataUseCase`).

### `presentation/screens/`

#### [`MonitoringScreen.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/screens/MonitoringScreen.kt)
- Detail monitoring view combining `SensorViewModel.sensorState` and `core.ble.BleViewModel.bleState`.
- Layout: `MonitoringTopBar` (`"Live Monitor"` + `"LIVE"` badge) → `SessionTimerSection` → `PlantarPressureCard` → `TempAsymmetryCard` → side-by-side `SingleFootTempCard`s (peak temp status: `"No Data"`, `"Elevated"` ≥ `35.0f`, `"Optimal"` — qualitative per UX Rule R1/R5) → `"Reset Live Session"` button (calls `viewModel.endSession()` and `bleViewModel.resetSessionStats()`).

### `presentation/components/`

| File | Summary |
|---|---|
| [`PlantarPressureCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/PlantarPressureCard.kt) | Dual-foot Canvas heatmap clipped to a cubic Bézier foot silhouette (`mirrored = true` for right foot). Renders smooth radial gradient heat clouds using `DashboardColors.Heatmap00..Heatmap100` when connected **and** `>= 3` sensors exceed `1.0f` kPa; otherwise shows an idle blue silhouette. Disconnected feet show a dashed neutral silhouette with `"No Signal"` and `"– –"` footer readouts. Resolves 5 zone pressures directly from `zonePressures` (falling back to indices `0, 10, 14, 17, 30` of the 50-cell grid). Shows `"5-zone view requires firmware v2"` when `!pressureMap.isZoned && anyConnected`. |
| [`SessionTimerSection.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/SessionTimerSection.kt) | Displays `MM:SS` session duration with status dot/label: `"Disconnected"`, `"Recording Active"`, or `"Paused"`. |
| [`StepsMetricCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/StepsMetricCard.kt) | Daily step progress ring (`stepGoal = 10_000`), `WalkStateBadge` (`"Disconnected"`, `"Standing"`, `"Moving…"`, `"Walking"`), and a horizontally scrollable 24-bar hourly activity chart that auto-scrolls to the current hour. Note: `combinedAccelMag` parameter is accepted but unused in rendering. |
| [`TempAsymmetryCard.kt`](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/sensor/presentation/components/TempAsymmetryCard.kt) | UX-compliant (R1/R5/R6) bilateral temperature balance card. Never shows raw ΔT numbers to the patient: renders `"NO DATA"` when either reading is `<= 0f`, `"TIME TO CHECK"` (calm `DashboardColors.Yellow`) when `|L - R| >= 2.2f`, and `"BALANCED"` (`DashboardColors.GreenMint`) otherwise. |
