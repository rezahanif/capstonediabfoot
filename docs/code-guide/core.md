# Core & Entry-Point Code Guide

Reference guide for the application entry points and every live file under `app/src/main/java/com/project/insole/core/`.

---

## Package Overview

| Package / File | Role |
|---|---|
| Entry points (`InsoleApp.kt`, `MainActivity.kt`) | Hilt bootstrap, runtime permissions, BLE startup trigger, and Compose `NavHost` |
| `core/ble/` | Dual-insole GATT lifecycle, scanning, auto-reconnect, pairing UI, and debug TCP bridge |
| `core/database/` | Room database (`insole_db` v6), 4 entities, and 4 DAOs |
| `core/di/` | Hilt singleton providers, Room migrations (`v2→v6`), and repository bindings |
| `core/network/` | OkHttp API client, JWT session storage, auth service, and unwired Supabase scaffold |
| `core/notifications/` | Android notification channels and local alert builders |
| `core/presentation/` | Shared UI component (`InsoleToast`) |
| `core/security/` | Unwired AES-256-GCM E2EE scaffold |
| `core/theme/` | Brand color palettes, Material 3 theme wrapper, and typography |

### How Sub-Packages Interact

```text
InsoleApp (@HiltAndroidApp)
   └── MainActivity (@AndroidEntryPoint)
         ├── Requests BLE + POST_NOTIFICATIONS permissions
         ├── Calls BleConnectionManager.initializeBleConnection()
         │     ├── Reads saved MACs from SharedPreferences ("ble_config")
         │     ├── Watches InsoleBleManager.{left,right}DeviceState with ReconnectPolicy
         │     └── Drives InsoleBleManager.connect() / startScanning()
         ├── Checks SessionManager.isAuthenticated() → startDestination ("main" | "landing")
         └── Hosts NavHost with shared BleViewModel
               ├── BleViewModel ← InsoleBleManager flows + SensorRepository flows
               └── BleDevicePairingScreen → renders ScannedDevice list + InsoleToast
```

Data and infrastructure flow:
- **`core/di/AppModule.kt`** instantiates `InsoleBleManager`, `BleConnectionManager`, `InsoleNotificationManager`, and `InsoleDatabase` (with non-destructive migrations) as `@Singleton`s.
- **`core/di/RepositoryModule.kt`** binds feature repository interfaces to implementations (`SensorRepository`, `ThresholdsConfigRepository`, `YesterdayMetricsReloader`).
- **`core/network/InsoleApiClient.kt`** depends on `SessionManager` to inject `Authorization: Bearer <token>` and clear expired sessions on HTTP `401`. `InsoleAuthService` calls `InsoleApiClient` and persists auth results into `SessionManager`.

### Cleanup & Unwired Scaffolds

- **Deleted dead code:** `core/ble/permission/BlePermissionManager.kt` and `core/ble/security/BleSecurityHandler.kt` were removed as unused dead code (runtime permissions live in `MainActivity.kt`).
- **Unused helpers pruned:** Unused helper methods have already been removed from `InsoleBleManager.kt`, `BleConnectionManager.kt`, `SessionManager.kt`, and `InsoleNotificationManager.kt`.
- **Empty placeholder:** [BLEReconnectionPolicy.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BLEReconnectionPolicy.kt) is currently an empty file (0 bytes).
- **Deliberate unwired scaffolds (TD-4):** [EncryptionManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/security/EncryptionManager.kt) and [SupabaseClient.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/SupabaseClient.kt) are retained as inactive placeholders per [TECH_DEBT.md](file:///Users/reza/capstonediabfoot/docs/TECH_DEBT.md) (TD-4).

---

## Application Entry Points

### [InsoleApp.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/InsoleApp.kt)
- Minimal `Application` subclass annotated with `@HiltAndroidApp` to trigger Hilt dependency graph generation.

### [MainActivity.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/MainActivity.kt)
- Single `@AndroidEntryPoint` `ComponentActivity` hosting the entire Compose app.
- **Injected singletons:** `BleConnectionManager`, `SessionManager`.
- **Startup flow (`onCreate`):**
  1. Calls `requestBluetoothPermissions()`:
     - API `< 31`: requests `ACCESS_FINE_LOCATION`.
     - API `31+`: requests `BLUETOOTH_SCAN` and `BLUETOOTH_CONNECT`.
     - API `33+`: also requests `POST_NOTIFICATIONS`.
  2. Calls `bleConnectionManager.initializeBleConnection()`.
  3. Sets Compose content wrapped in `InsoleTheme`, creates a `NavHost` and a shared `BleViewModel` (passed to both `main` and `pairing`).
  4. Chooses `startDestination`: `"main"` if `sessionManager.isAuthenticated()`, otherwise `"landing"`.
- **Routes:** `landing`, `login`, `signup`, `main`, `pairing`, `settings`, `diagnostics`.

---

## `core/ble/` — Bluetooth Low Energy

| File | Responsibility |
|---|---|
| [InsoleBleManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/InsoleBleManager.kt) | Core dual-GATT BLE manager, scanner, CCCD queue, telemetry `SharedFlow`, debug TCP bridge |
| [BleConnectionManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleConnectionManager.kt) | Persists one MAC address per foot, triggers startup reconnect, runs auto-retry watchers |
| [ReconnectPolicy.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/ReconnectPolicy.kt) | Pure Kotlin retry counter (5 attempts, 5 s interval), unit-testable |
| [BLEReconnectionPolicy.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BLEReconnectionPolicy.kt) | Empty file (0 bytes) — superseded by `ReconnectPolicy.kt` |
| [InsoleUUIDs.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/InsoleUUIDs.kt) | Firmware service/characteristic UUID constants and side identification helper |
| [BleDeviceState.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/model/BleDeviceState.kt) | Sealed connection state model (`Disconnected`, `Connecting`, `Connected`, `Discovering`, `Error`) |
| [BleViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleViewModel.kt) | `@HiltViewModel` bridging BLE state and `SensorRepository` streams into `BleUiState` |
| [BleDevicePairingScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleDevicePairingScreen.kt) | Compose UI for scanning and pairing both left and right insoles |

### [InsoleBleManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/InsoleBleManager.kt)
- Extends `BluetoothGattCallback` and manages **two concurrent connections** (`activeGatts: ConcurrentHashMap<String, BluetoothGatt>`) with permanent side mapping (`addressToSide: ConcurrentHashMap<String, Boolean>`).
- **Data types:** `BleDataPacket(data, isLeft, deviceAddress)` and `ScannedDevice(name, address, rssi, serviceUuid)`.
- **Exposed state flows:** `leftDeviceState`, `rightDeviceState`, `scannedDevices`, `isScanning`, `isBluetoothEnabledFlow`, and multicast `telemetryFlow` (`MutableSharedFlow` with `extraBufferCapacity = 64`).
- **Telemetry backpressure:** Uses non-suspending `tryEmit()` on the binder thread; counts overflows in `droppedPacketCount` and logs a throttled warning (at most once every 5 s).
- **Scanning:** `startScanning()` uses an unfiltered `SCAN_MODE_LOW_LATENCY` scan for chipset compatibility, then filters in `scanCallback` for recognized insole UUIDs or names containing `"Insole"`. Results are sorted by recognized UUID, then `"Smart_Insole"` name, then RSSI.
- **Connection & GATT lifecycle:**
  - `connect(deviceAddress, isLeft)`: clears `isUserInitiatedDisconnect`, resolves side, closes any stale GATT for that address, and calls `connectGatt(..., TRANSPORT_LE)` (on API 23+). Ignored while `isDebugBridgeActive` is `true`.
  - `disconnect(deviceAddress?)`: sets `isUserInitiatedDisconnect = true` and disconnects one or all active GATTs (closing happens in `onConnectionStateChange`).
  - `onConnectionStateChange`: requests `MTU = 512` before service discovery (falling back to `discoverServices()` on failure). On disconnect, clears queued CCCD writes for that GATT and only removes map entries if the callback belongs to the current active GATT.
  - `onServicesDiscovered`: re-evaluates side from authoritative GATT services (correcting any earlier guess), then calls `queueNotifications(gatt)`.
- **Serialized CCCD writes:** `queueNotifications()` / `writeNextDescriptor()` / `onDescriptorWrite()` queue all notify-capable characteristics and write the CCCD (`0x2902`) one at a time so Android's BLE stack does not drop writes. Currently subscribes to all notify characteristics (see TD-5 in [TECH_DEBT.md](file:///Users/reza/capstonediabfoot/docs/TECH_DEBT.md)).
- **Android 13+ compatibility:** Implements both the API 33+ 3-arg `onCharacteristicChanged` and deprecated 2-arg overload (returning early in the legacy overload on API 33+ to avoid duplicate dispatch).
- **Side identification (`determineSideFromGatt`):** Service UUID → scanned device cache → `gatt.device.name` → fallback `true` (left).
- **Debug telemetry bridge:** `init` starts a background TCP `ServerSocket(9999)` that accepts `LEFT:<payload>`, `RIGHT:<payload>`, or `DISCONNECT` lines, marks `isDebugBridgeActive = true`, and injects packets via `injectDebugTelemetry()`.

### [BleConnectionManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleConnectionManager.kt)
- `@Singleton` managing per-foot persistence (`SharedPreferences` `"ble_config"`) and automatic reconnection.
- **Storage keys:** `saved_left_address`, `saved_right_address`, `saved_left_name`, `saved_right_name`. Migrates legacy single-slot `saved_insole_device_address` to the LEFT slot on startup.
- **Key methods:**
  - `initializeBleConnection()`: verifies BT is enabled, runs legacy migration, starts per-side reconnect watchers, and reconnects saved insoles (or starts scanning if none are saved). If both slots hold the exact same address, connects with `isLeft = null` so service discovery resolves the true side.
  - `saveDeviceConnection(deviceAddress, deviceName, isLeft)`: saves the address for one foot and clears the opposite slot if it holds the same MAC.
  - `getSavedDeviceAddress(isLeft)`: retrieves the persisted MAC for a foot.
- **Reconnect watchers:** `watchSideForReconnect()` persists the connected address on `Connected` and resets its `ReconnectPolicy`. On `Disconnected`, `maybeScheduleRetry()` waits `retryIntervalMs` and reconnects unless `isUserInitiatedDisconnect`, `isDebugBridgeActive`, BT is off, or the side is already busy.

### [ReconnectPolicy.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/ReconnectPolicy.kt)
- Pure Kotlin class (no Android imports) tracking retry budget per device side.
- Defaults: `MAX_RECONNECTION_ATTEMPTS = 5`, `RECONNECTION_INTERVAL_MS = 5000L`.
- Methods: `shouldRetry()`, `onRetryScheduled()`, `onConnected()`, `reset()`.

### [InsoleUUIDs.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/InsoleUUIDs.kt)
- Defines `LEFT_SERVICE`, `LEFT_CHARACTERISTIC`, `RIGHT_SERVICE`, and `RIGHT_CHARACTERISTIC` matching the ESP32 firmware.
- `identifySide(uuid, name)` returns `"LEFT"`, `"RIGHT"`, or `"UNKNOWN"` (UUID checked before name).

### [BleDeviceState.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/model/BleDeviceState.kt)
- Sealed class representing per-insole connection state: `Disconnected`, `Connecting`, `Connected`, `Discovering`, `Error(val message: String)`.

### [BleViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleViewModel.kt)
- `@HiltViewModel` injecting `InsoleBleManager` and `SensorRepository`.
- Exposes `bleState: StateFlow<BleUiState>` containing BT/scan state, per-side `BleDeviceState`, live & peak temperatures/pressures, `totalSteps`, `hourlySteps`, `walkState`, `combinedAccelMag`, raw packet strings/sequence counters, and `errorMessage`.
- `BleUiState` computed flags: `isLeftConnected`, `isRightConnected`, `isBothConnected`, `isEitherConnecting`.
- Clears live temp, pressure, and raw data for a side when it disconnects and surfaces a disconnect error message.
- Actions: `checkBluetoothEnabled()`, `startScanning()`, `stopScanning()`, `connectToDevice()`, `disconnect()`, `resetSessionStats()`.

### [BleDevicePairingScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/ble/BleDevicePairingScreen.kt)
- Composable screen using `DashboardColors` tokens and `InsoleToast` overlays.
- Checks Bluetooth state on mount, shows scanning spinner or "Start Scanning" button, and renders a `LazyColumn` of `DeviceCard` items with side badge (`LEFT`/`RIGHT`), MAC address, truncated UUID, and Pair/Paired button.
- **"Proceed to Dashboard"** button appears only when **both** left and right insoles are `BleDeviceState.Connected`.

---

## `core/database/` — Local Persistence (Room)

### [InsoleDatabase.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/InsoleDatabase.kt)
- Room database (`version = 6`, `exportSchema = false`, DB file `"insole_db"`) exposing `stepDao()`, `hourlyStepDao()`, `dailyFootMetricDao()`, and `notificationDao()`.

### Entities

| Entity | Table | Primary Key | Key Columns & Notes |
|---|---|---|---|
| [StepEntity.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/StepEntity.kt) | `steps` | `date` (`YYYY-MM-DD`) | `count`, `leftCount`, `rightCount` (added in v3) |
| [HourlyStepEntity.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/HourlyStepEntity.kt) | `hourly_steps` | `(date, hour)` | `hour` (0–23), `count` |
| [DailyFootMetricEntity.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/DailyFootMetricEntity.kt) | `daily_foot_metrics` | `date` (`YYYY-MM-DD`) | Raw per-foot temp min/max/sum/samples, peak pressure kPa, `wearMinutes`; clean (wear-gated) temp/wear/stance-pressure columns + `consecutiveThermalDays` & `sustainedThermalSide` (added in v6). Includes computed properties (`leftAvgTemp`, `thermalAsymmetryC`, `cleanThermalAsymmetryC`, `cleanStanceMeanPressureKpa`, `isSustainedHotspot2Day`, `thermalExceed`, `pressureExceed`, `isValidSwell`, `riskLevel`). |
| [NotificationEntity.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/entity/NotificationEntity.kt) | `notifications` | `id` (UUID) | `promptId`, `title`, `message`, `severity`, `foot`, `timestamp`, `thresholdVersion` (default `"v1"`), `read` |

### DAOs

| DAO | Key Operations |
|---|---|
| [StepDao.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/StepDao.kt) | `getStepsForDate`, `getStepsFlowForDate`, `insertOrUpdateSteps`, `deleteOldSteps(limit = 62)` |
| [HourlyStepDao.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/HourlyStepDao.kt) | `getHourlyStepsForDate`, `getStepsForHour`, `insertOrUpdate`, transactional lossless `addSteps(date, hour, diff)` (`UPDATE`-first with `INSERT` fallback), `deleteOldHourlySteps(daysLimit = 8)` |
| [DailyFootMetricDao.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/DailyFootMetricDao.kt) | `getMetricsForDate`, `getMetricsFlowForDate`, `getMetricsSince`, `getMetricsFlowSince`, `insertOrUpdateMetrics`, `deleteMetricsForDate`, `clearAllMetrics`, `deleteOldMetrics(limit = 62)` |
| [NotificationDao.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/database/dao/NotificationDao.kt) | `getRecentNotificationsFlow(limit = 50)`, `getRecentNotifications`, `insertNotification`, `markAsRead`, `deleteOldNotifications(keepLimit = 100)` |

---

## `core/di/` — Dependency Injection

### [AppModule.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/di/AppModule.kt)
- `@Module @InstallIn(SingletonComponent::class)` providing singletons for:
  - `InsoleBleManager`, `BleConnectionManager`, `InsoleNotificationManager`
  - `InsoleDatabase` (`"insole_db"`) with **real non-destructive migrations** (never `fallbackToDestructiveMigration`):
    - `MIGRATION_2_3`: adds `leftCount`, `rightCount` to `steps`.
    - `MIGRATION_3_4`: creates `daily_foot_metrics` (TD-7).
    - `MIGRATION_4_5`: creates `notifications`.
    - `MIGRATION_5_6`: adds clean-data metrics and 2-day consecutive hotspot columns to `daily_foot_metrics`.
  - All 4 DAOs (`StepDao`, `HourlyStepDao`, `DailyFootMetricDao`, `NotificationDao`).

### [RepositoryModule.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/di/RepositoryModule.kt)
- Abstract `@Module @InstallIn(SingletonComponent::class)` using `@Binds` for:
  - `SensorRepositoryImpl` → `SensorRepository`
  - `ThresholdsConfigRepositoryImpl` → `ThresholdsConfigRepository`
  - `BleSensorDataSource` → `YesterdayMetricsReloader`

---

## `core/network/` — Cloud API & Session

| File | Responsibility |
|---|---|
| [ApiConfig.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/ApiConfig.kt) | Build-time API base URL (`BuildConfig.API_BASE_URL`) and debug-only localhost fallback (`http://localhost:8080`) |
| [InsoleApiClient.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/InsoleApiClient.kt) | OkHttp wrapper with Bearer JWT interceptor, 401 session clearing, debug localhost fallback, and error mapping |
| [InsoleAuthService.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/InsoleAuthService.kt) | Google ID-token login (`/v1/auth/google`), dev convenience login, and `ensureSession()` |
| [SessionManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/SessionManager.kt) | `SharedPreferences` (`"insole_cloud_session"`) storing `jwt_token`, `user_role`, and `pseudo_id` |
| [SupabaseClient.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/SupabaseClient.kt) | **Unwired scaffold (TD-4):** placeholder client wrapper and `NetworkException` sealed class |

### [InsoleApiClient.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/InsoleApiClient.kt)
- Configured with `connectTimeout = 10s`, `readTimeout = 15s`, `writeTimeout = 15s`.
- **Auth interceptor:** Attaches `Authorization: Bearer <token>` when `SessionManager.getToken()` is present and no `Authorization` header was set explicitly. Automatically calls `sessionManager.clearSession()` on HTTP `401`.
- **Methods:** `get(path, headers)`, `post(path, jsonBody, headers)`, `delete(path, headers)` — all run on `Dispatchers.IO` and return `Result<String>`.
- **Debug fallback:** On `IOException` when `BuildConfig.DEBUG` is `true` and `baseUrl` uses `https://`, retries against `ApiConfig.LOCAL_FALLBACK_URL` (`adb reverse tcp:8080 tcp:8080`). Release builds never probe localhost.
- **Error mapping:** Defines `ApiException(code, rawMessage)` (maps 400, 401, 403, 404, 409, 5xx to user-friendly copy) and `Throwable.toUserFriendlyMessage()`.

### [InsoleAuthService.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/InsoleAuthService.kt)
- `loginWithGoogle(idToken)`: posts `{"id_token": ...}` to `/v1/auth/google`, parses `token`, `role`, and optional `pseudo_id`, and stores them via `SessionManager.saveSession()`.
- `loginDevPatient()`: delegates to `loginWithGoogle("dev-patient")` (for `ALLOW_DEV_AUTH=true` dev servers).
- `ensureSession()`: returns success immediately if authenticated, otherwise calls `loginDevPatient()`.

### [SessionManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/network/SessionManager.kt)
- `open class` accepting a nullable `SharedPreferences?` (plus `@Inject` constructor taking `@ApplicationContext`).
- Methods: `getToken()`, `getPseudoId()`, `isAuthenticated()`, `saveSession(token, role, pseudoId)`, `clearSession()`.

---

## `core/notifications/` — Local Alerts

### [InsoleNotificationManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/notifications/InsoleNotificationManager.kt)
- Creates 3 `NotificationChannel`s on API 26+ during `init`:
  - `critical_alerts` (`IMPORTANCE_HIGH`, vibration & badge enabled)
  - `general_notifications` (`IMPORTANCE_DEFAULT`, badge enabled)
  - `device_status` (`IMPORTANCE_LOW`)
- Guards every `notify()` call on API 33+ by checking `POST_NOTIFICATIONS` permission.
- **Alert methods:**
  - `sendPressureAlert(title, message, affectedZone, severity)` — uses `critical_alerts`, `PendingIntent` to `MainActivity`, alarm sound & red LED for `AlertSeverity.CRITICAL`.
  - `sendConnectionStatusNotification(isConnected, deviceName)` — uses `device_status`.
  - `sendBatteryLowWarning(batteryLevel, deviceName)` — uses `device_status` with vibration.
  - `sendCalibrationReminder()` — uses `general_notifications`.
  - `sendThermalAlert(title, message)` — uses `critical_alerts`, `PendingIntent` to `MainActivity`.
- Defines `AlertSeverity` enum: `INFO`, `WARNING`, `CRITICAL`.

---

## `core/presentation/` — Shared UI Components

### [InsoleToast.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/presentation/components/InsoleToast.kt)
- Defines `ToastType` (`Success`, `Info`, `Warning`, `Error`, `Pairing`) and `ToastData(title, description, type, isVisible)`.
- `InsoleToast(data, onDismiss, modifier)` renders an animated slide-in/fade-in floating card with status icon badge, title/description, and either a `CircularProgressIndicator` (for `Pairing`) or a dismiss button.
- Currently used by `BleDevicePairingScreen`.
- *Note:* Uses hardcoded `Color(0x…)` literals rather than `DashboardColors` tokens.

---

## `core/security/` — Encryption Scaffold

### [EncryptionManager.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/security/EncryptionManager.kt)
- **Unwired scaffold (TD-4):** Placeholder `object` for AES-256-GCM end-to-end encryption (`AES/GCM/NoPadding`, 12-byte random IV prepended to ciphertext, 128-bit auth tag).
- Uses `java.util.Base64` for JVM unit-test compatibility.
- Functions: `generateSecretKey()`, `encrypt(data, secretKey)`, `decrypt(encryptedBase64, secretKey)`. Not yet wired into active data flows.

---

## `core/theme/` — Design System Tokens

| File | Responsibility |
|---|---|
| [DashboardTheme.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/DashboardTheme.kt) | `DashboardColors` — locked brand palette (`Background`, `Navy`, `Brand`, `Green`, `Yellow`, `Alert`, `SideRight`, etc.), plantar foot silhouette/neutral tokens, and the 8-stop heatmap spectrum (`Heatmap00`–`Heatmap100`, TD-9) |
| [AuthColors.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/AuthColors.kt) | `AuthColors` — dark-blue gradient and input tokens for auth screens (`GradientTop`, `GradientBottom`, `ButtonBg`, `CardBg`, `InputBorder`, `InputBg`, `Hint`, `Divider`) |
| [Theme.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/Theme.kt) | `InsoleTheme` composable wrapping Material 3 `MaterialTheme` with light/dark schemes and `InsoleTypography` (note: uses default template purple/teal `Color` values rather than `DashboardColors`) |
| [Type.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/core/theme/Type.kt) | `InsoleTypography` defining `headlineSmall` (24 sp Bold), `bodyMedium` (14 sp Normal), and `labelSmall` (12 sp Medium) |
