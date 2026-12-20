# Feature Code Guide — `auth`, `main`, `tracking`, `trends`, `notifications`, `diagnostics`, `settings`

This guide documents every live source file across seven feature packages under `app/src/main/java/com/project/insole/features/`. The `sensor/` feature is covered separately.

All links use `file://` URIs pointing to the workspace source tree.

## Quick Overview

| Feature | Files | Primary Role | Key Persistence / APIs |
| --- | ---: | --- | --- |
| [`auth/`](#1-auth) | 7 | Patient-only login, sign-up, and landing UI | `POST /v1/auth/login`, `POST /v1/auth/register`, `SessionManager` |
| [`main/`](#2-main) | 2 | Bottom-tab shell (`NavHost`) and shared tab ViewModels | In-memory Compose `NavHost` (`home_tab`, `monitoring_tab`, `alert_tab`, `trend_tab`) |
| [`tracking/`](#3-tracking) | 7 | Home dashboard summary cards and connection badges | Reads `SensorViewModel` & `BleViewModel` state |
| [`trends/`](#4-trends) | 2 | 7-day activity, thermal balance, and wear-time adherence | Room: `StepDao`, `DailyFootMetricDao` |
| [`notifications/`](#5-notifications) | 10 | Patient guidance rule engine, versioned thresholds, alert history | Room: `NotificationDao`, `SharedPreferences`, `GET /v1/config/thresholds` |
| [`diagnostics/`](#6-diagnostics) | 7 | Doctor/engineer raw telemetry inspection and 2-day hotspot seeder | `InsoleBleManager`, `BleSensorDataSource`, Room: `DailyFootMetricDao` |
| [`settings/`](#7-settings) | 4 | Doctor pairing, navigation to device/diagnostics, data export | `SharedPreferences`, `/v1/pairing/*`, `DataExportManager` |

---

## 1. `auth/`

Handles landing presentation, patient sign-in, registration, and session logout.

> **Cleanup note:** `CheckSessionUseCase` was recently removed. Session persistence is managed directly via `SessionManager` inside `AuthViewModel` and `LogoutUseCase`.

### Data Layer
- **[RemoteDataSource.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/data/RemoteDataSource.kt)** (`@Singleton`)
  - Defines `AuthResult(token, role, pseudoId, displayName)`.
  - `signIn(email, password)`: Sends JSON to `POST /v1/auth/login` via `InsoleApiClient` and parses `AuthResult`.
  - `signUp(email, password, displayName = "")`: Sends JSON (omitting `display_name` when blank) to `POST /v1/auth/register` and parses `AuthResult`.

### Domain Layer
- **[AuthUseCases.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/domain/AuthUseCases.kt)**
  - `LoginUseCase`: Trims email, rejects empty email or password with `IllegalArgumentException`, delegates to `RemoteDataSource.signIn`, and **enforces patient-only access** (`authResult.role.lowercase() != "patient"` throws `IllegalStateException` directing doctors to the Doctor Web Portal).
  - `LogoutUseCase`: Calls `sessionManager.clearSession()` and returns `Result.success(Unit)`.
- **[SignUpUseCase.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/domain/SignUpUseCase.kt)**
  - Validates that trimmed email contains `"@"` and `password.length >= 6`.
  - Delegates to `RemoteDataSource.signUp` and applies the same patient-only role check.

### Presentation Layer
- **[AuthViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/AuthViewModel.kt)** (`@HiltViewModel`)
  - Exposes `StateFlow<AuthUiState>` (`isLoading`, `isLoggedIn`, `errorMessage`).
  - `login(email, password)` / `signUp(email, password, displayName)`: On success, persists credentials via `sessionManager.saveSession(auth.token, auth.role, auth.pseudoId)` and sets `isLoggedIn = true`. On failure, surfaces `exception.message` (with generic fallbacks `"Authentication failed"` / `"Registration failed"`).
  - `logout()`: Invokes `LogoutUseCase` and resets state to `AuthUiState(isLoggedIn = false)`.
- **[LandingScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/screens/LandingScreen.kt)**
  - Gradient entry screen using `AuthColors`, decorative concentric circles, `R.drawable.insole_hero`, three icon bubbles (`connect`, `foot`, `stat`), `"SmartInsole / Smarter Steps / Better You"` header, and two overlapping pill CTAs (`SIGN IN`, `SIGN UP`).
- **[LoginScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/screens/LoginScreen.kt)**
  - Observes `viewModel.authState`. Displays `state.errorMessage` via `InsoleToast` (auto-hides after 5 seconds).
  - Email and password fields with password visibility toggle, placeholder `"Forget password?"` clickable (`TODO`), `"Sign In"` pill button calling `viewModel.login(email, password)`, and footer link to sign-up.
  - Triggers `onNavigateToHome()` in a `LaunchedEffect(Unit)` when `state.isLoggedIn` becomes `true`.
- **[SignUpScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/auth/presentation/screens/SignUpScreen.kt)**
  - Mirrors `LoginScreen` layout with email, password, and re-enter password fields.
  - Enables the submit button only when `!state.isLoading`, all fields are non-blank, and `password == rePassword`. Calls `viewModel.signUp(email.trim(), password)` (does not collect a display name).
  - *Notable detail:* defines private `Color(...)` literals at the top of the file rather than importing `AuthColors`.

---

## 2. `main/`

Hosts the authenticated app's 4-tab navigation shell and bottom navigation bar.

- **[MainScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/main/presentation/MainScreen.kt)**
  - Creates a dedicated `rememberNavController()` for the four tabs:
    - `"home_tab"` → `DashboardScreen` (receives shared `sensorViewModel`, `bleViewModel`, and callbacks `onNavigateToPairing`, `onNavigateToSettings`, `onLogout`).
    - `"monitoring_tab"` → `MonitoringScreen` (receives shared `sensorViewModel` and `bleViewModel`).
    - `"alert_tab"` → `NotificationsScreen` (receives shared `notificationsViewModel`).
    - `"trend_tab"` → `TrendsScreen` (creates a destination-scoped `hiltViewModel<TrendsViewModel>()`).
  - Scopes `SensorViewModel` and `NotificationsViewModel` to `MainScreen` so live telemetry and alert state stay alive across tab switches.
  - Uses `saveState = true`, `launchSingleTop = true`, and `restoreState = true` when switching tabs; each non-home tab's `onBack` navigates back to `"home_tab"` with `inclusive = true`.
- **[SausageBottomNav.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/main/presentation/components/SausageBottomNav.kt)**
  - Defines `NavItem(@DrawableRes icon, label)` and custom bottom bar `SausageBottomNav`.
  - Renders the active item as an expanded pill (`160.dp × 54.dp`) showing icon + uppercase label, and inactive items as `54.dp` circular icon buttons over a white rounded-top panel with shadow.
  - Animates vertical offset with `animateDpAsState(spring(DampingRatioLowBouncy, StiffnessMediumLow))` and clamps the value to `>= 0.dp` to prevent negative-padding crashes on bounce overshoot.
  - *Notable detail:* uses local `ColorNavBlue = Color(0xFF1F4784)` alongside `DashboardColors.Background`.

---

## 3. `tracking/`

Contains the Home dashboard screen and its UI components. Data is supplied exclusively by `SensorViewModel` and `BleViewModel` (no feature-local data layer or ViewModel).

- **[DashboardScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/screens/DashboardScreen.kt)**
  - Collects `viewModel.sensorState` and `bleViewModel.bleState`.
  - Computes `overallStatus` enforcing **UX-BRAND-SPEC Rule R5**: `!isConnected` → `OverallStatus.NO_DATA`, `state.thresholdAlerts.isNotEmpty()` → `OverallStatus.ATTENTION`, else `OverallStatus.ALL_CLEAR`.
  - Formats `lastCheckTime` with `"h:mm a"` using `Instant.now()` whenever connected (`null` otherwise).
  - Computes bilateral `pressureBalanceText`: `"N/A"` unless both insoles are connected; `"Balanced"` when both peaks are `0f` or `abs(leftPeak - rightPeak) <= 30f`; otherwise `"Uneven"`.
  - Vertical scrollable layout: `DashboardTopBar` → `GreetingSection` (`userName = "Reza"` hardcoded) → `SystemStatusCard` → bilateral `InsoleBatteryCard` row (tapping opens pairing) → `TemperatureMetricCard` + `StepsMetricCard` (`stepGoal = 10000`) row → `SyncDataButton`.
- **[DashboardTopBar.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/DashboardTopBar.kt)**
  - Shows `"SmartInsole"` title and a circular profile avatar button that expands a `DropdownMenu` with **Settings** (`onNavigateToSettings`) and **Logout** (`onLogout`).
- **[GreetingSection.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/GreetingSection.kt)**
  - Computes time-of-day greeting from `LocalTime.now().hour`: `4..11` `"Good Morning"`, `12..17` `"Good Afternoon"`, else `"Good Evening"`.
  - Displays a pill status badge: `CONNECTING...` (`Brand`), `MONITORING ACTIVE` (`Green`), or `OFFLINE` (`TextGray`), paired with `"Last check: <time>"`, `"Streaming live"`, or `"Insoles not connected"`.
- **[SystemStatusCard.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/SystemStatusCard.kt)**
  - Hero card displaying `SYSTEM STATUS` over `DashboardColors.StatusCard`.
  - Maps `isConnecting` (with spinner), `NO_DATA` (`"No data yet today"`), `ATTENTION` (`"Time to check"`), and `ALL_CLEAR` (`"All clear"`) to distinct headlines, body copy, and circular icons. Shrinks headline from `28.sp` to `22.sp` when length exceeds 12 characters.
- **[InsoleBatteryCard.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/InsoleBatteryCard.kt)**
  - Honest **TD-13 / Rule R7** display: shows numeric percentage and proportional ring only when `batteryPct in 1..100`.
  - When connected without battery ADC telemetry (`batteryPct == null` or `<= 0`), renders a full ring with a checkmark icon and `"Active / Powered"` rather than a fake `100%`. When disconnected, renders `"--"` and empty ring.
  - Displays a bottom badge for `pressureBalanceText` (`Balanced` → `GreenMint`, `Uneven` → `Yellow`, otherwise gray / `"N/A"`).
- **[TemperatureMetricCard.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/TemperatureMetricCard.kt)**
  - Receives pre-parsed `leftTempC`, `rightTempC`, and connection flags (never re-parses raw BLE strings).
  - Selects foot illustration drawables by temperature: disconnected → `abu`; `< 20°C` → `biru`; `20..25°C` → `hijau`; `25.1..30°C` → `kuning`; else `merah` (right foot mirrored via `scaleX = -1f`).
  - Displays both temperatures formatted to `%.1f°C` and their absolute difference in a bottom badge.
- **[SyncDataButton.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/tracking/presentation/components/SyncDataButton.kt)**
  - Full-width `"Refresh Data"` button (disabled with spinner and `"Refreshing..."` while `isRefreshing` is `true`).

---

## 4. `trends/`

Displays a 7-day rolling summary of steps, calm thermal balance categories, and daily wear-time adherence built purely from local Room tables.

> **Cleanup note:** `TrendsDataSource.kt` and `TrendsUseCases.kt` were deleted as dead code. `TrendsViewModel` queries `StepDao` and `DailyFootMetricDao` directly.

- **[TrendsViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/trends/presentation/TrendsViewModel.kt)** (`@HiltViewModel`)
  - Defines `DayActivity(dayLabel, steps, isToday)`, `ThermalStatus` (`NO_DATA`, `BALANCED`, `MILD_WARMTH`, `ATTENTION`), `DayThermalMetric(dayLabel, status, wearMinutes, isToday)`, and `TrendsUiState`.
  - Injects `StepDao` and `DailyFootMetricDao`. Calls `loadTrends()` in `init` (and `TrendsScreen` re-invokes it in `LaunchedEffect(Unit)` on entry).
  - **7-day Room query loop** (`offset` from `6 downTo 0`, oldest → newest, `"Today"` last, formatted `"yyyy-MM-dd"`):
    - **Steps:** reads `stepDao.getStepsForDate(dateStr)?.count ?: 0`; computes `totalSteps`, `activeDays` (`steps > 0`), and `mostActiveDay`.
    - **Thermal balance (TD-7, Rule R1):** reads `dailyFootMetricDao.getMetricsForDate(dateStr)` and buckets `thermalAsymmetryC` into calm categories without exposing raw °C values to the patient:
      - `null` or `leftSamples == 0 || rightSamples == 0` → `NO_DATA`
      - `< 1.5f` → `BALANCED`
      - `< 2.2f` → `MILD_WARMTH`
      - `>= 2.2f` → `ATTENTION`
    - **Weekly synthesis:** ignores `NO_DATA` days. If none remain, `overallThermalStatus = NO_DATA` (Rule R5). Otherwise takes the highest severity present (`ATTENTION` > `MILD_WARMTH` > `BALANCED`).
    - **Wear-time adherence:** sums `wearMinutes` across all 7 days, counts `daysWithWearCount` where `wearMinutes >= 15`, and computes `averageWearMinutesPerDay = totalWearMinutes / daysWithWearCount` (or `0`).
- **[TrendsScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/trends/presentation/components/TrendsScreen.kt)**
  - Renders `TrendsTopBar` → `WeekSummaryCard` (hero card with formatted step total and plain-language takeaway) → `LAST 7 DAYS` (`EmptyHistoryCard` when `totalSteps == 0`, else `WeekListCard` with proportional `DayRow` bars) → `THERMAL BALANCE` (`ThermalBalanceCard` with status dot, calm copy, and 7-day dot timeline) → `DAILY WEAR TIME` (`DailyWearTimeCard` showing formatted `Xh Ym` average, `"N of 7 days"` badge, and progress bar toward a 360-minute / 6-hour daytime target) → supportive footnote card.

---

## 5. `notifications/`

Implements the calm patient guidance system: versioned offline-first thresholds, a pure-Kotlin stateful rule engine, Room-backed notification history, and the Alerts tab UI.

> **Cleanup note:** Unused use-case classes in `NotificationUseCases.kt` were removed; only the `NotificationSummary` domain model remains.

### Architecture Flow

```mermaid
flowchart LR
    Remote["ThresholdsConfigRemoteDataSource\nGET /v1/config/thresholds"] --> Repo["ThresholdsConfigRepositoryImpl"]
    Local["ThresholdsConfigLocalDataSource\nSharedPreferences"] <--> Repo
    Repo -->|StateFlow ThresholdsConfig| VM["NotificationsViewModel"]
    BLE["InsoleBleManager\nleft/right connection"] --> VM
    Sensor["SensorRepository\nInsoleSensorData & ClinicalScoringVariables"] --> VM
    VM -->|RuleInput| Engine["PromptRuleEngine\n(persistence + cooldowns + Clock)"]
    Engine -->|PromptEvaluation| VM
    VM -->|save once per occurrence| NDS["NotificationDataSource\n(Room NotificationDao)"]
    NDS -->|Flow history| VM
    VM -->|NotificationsUiState| UI["NotificationsScreen"]
```

### Data Layer
- **[NotificationDataSource.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/NotificationDataSource.kt)** (`@Singleton`)
  - Defines `NotificationRecord` and wraps `NotificationDao`.
  - `getNotificationsFlow(limit = 50)`: Reactive `Flow<List<NotificationRecord>>`.
  - `getNotificationHistory(limit = 50)`: One-shot suspend fetch returning `Result`.
  - `saveNotification(...)`: Inserts a `NotificationEntity` with random UUID, current timestamp, `thresholdVersion`, and `read = false`, then trims old records keeping the latest `100`.
  - `markAsRead(id)` and `clearOldNotifications(keepLimit = 50)`.
- **[ThresholdsConfigLocalDataSource.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/ThresholdsConfigLocalDataSource.kt)** (`@Singleton`)
  - Stores active `ThresholdsConfig` fields as primitive `SharedPreferences` entries (`"thresholds_config"`).
  - `load()` returns `null` when no `version` key is cached (caller falls back to `ThresholdsConfig.DEFAULT`). Handles nullable `userWeightKg` via `prefs.contains(...)` / `editor.remove(...)`.
- **[ThresholdsConfigRemoteDataSource.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/ThresholdsConfigRemoteDataSource.kt)** (`@Singleton`)
  - Calls `authService.ensureSession()`, then fetches `GET /v1/config/thresholds` via `InsoleApiClient`.
  - Parses JSON into `ThresholdsConfig` (`pressure_persistence_count` defaults to `ThresholdsConfig.DEFAULT.pressurePersistenceCount`; `user_weight_kg` is optional/nullable).
- **[ThresholdsConfigRepositoryImpl.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/data/ThresholdsConfigRepositoryImpl.kt)** (`@Singleton`)
  - Initializes `_config` from `localDataSource.load() ?: ThresholdsConfig.DEFAULT`.
  - `refresh()` calls `remoteDataSource.fetch()`. Only adopts and persists the remote config if `remote.version.isNotBlank()`; silently retains the active config on failure/offline.

### Domain Layer
- **[NotificationUseCases.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/domain/NotificationUseCases.kt)**
  - Contains `NotificationSummary(id, title, message, type, timestamp, read)` — the UI-facing history item mapped in `NotificationsViewModel`.
- **[ThresholdsConfig.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/domain/ThresholdsConfig.kt)**
  - Versioned clinical configuration (`version`, `thermalDeltaWarningC`, `thermalPersistenceCount`, `thermalCooldownMinutes`, `pressureWarning`, `pressureCooldownMinutes`, `pressurePersistenceCount = 3`, `userWeightKg = null`).
  - `DEFAULT` (`version = "v1"`) mirrors `SensorConstants` (`TEMPERATURE_DIFF_WARNING`, `PRESSURE_THRESHOLD_WARNING`) with thermal persistence `3`, thermal cooldown `60 min`, pressure cooldown `30 min`, pressure persistence `3`.
  - **`effectivePressureWarning()`**: Scales `pressureWarning` allometrically by body weight relative to `DEFAULT_REFERENCE_WEIGHT_KG` (`60.0 kg`):
    - `factor = (weight / 60.0).pow(0.67)`
    - Caps result at `MAX_SCALED_PRESSURE_WARNING_KPA = 2800` for patient safety.
    - Returns unscaled `pressureWarning` if `weight <= 0f`.
- **[ThresholdsConfigRepository.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/domain/ThresholdsConfigRepository.kt)**
  - Interface exposing `val config: StateFlow<ThresholdsConfig>` and `suspend fun refresh()`.
- **[PromptRuleEngine.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/domain/PromptRuleEngine.kt)**
  - Pure Kotlin, unit-testable stateful rule evaluator with injected monotonic `Clock` (`SystemClock` by default).
  - Models: `PromptSeverity` (`ATTENTION`, `INFO` — deliberately no `"critical"`), `OverallStatus` (`ALL_CLEAR`, `ATTENTION`, `NO_DATA`), `FootSide` (`LEFT`, `RIGHT`), `DomainPrompt`, `RuleInput`, `PromptEvaluation`.
  - `updateConfig(new)`: If `new != config`, replaces config and **clears `lastShownAtMs` and `consecutiveCounts`** so the new regime starts clean.
  - `evaluate(input)`:
    1. **Disconnected / null data:** immediately returns `OverallStatus.NO_DATA` with a single `INFO` prompt `"NO_DATA"` (Rule R5).
    2. **Risk scoring:** computes `thermalExceed` (requires both feet connected) and `pressureExceed` (per connected foot when stance/worn-clean or unspecified), then calls `ClinicalScoringVariables.calculateRisk(thermalExceed, pressureExceed)` to obtain `(riskLevel, isValidSwell)`.
    3. **Thermal rule (bilateral only):**
       - When `clinicalVariables != null`: follows the 2-day Armstrong/IWGDF sustained hotspot rule (`clinical.isSustainedHotspot2Day && clinical.sustainedThermalSide != null`). Day-1 observation alone does not fire. Checks cooldown (`thermalCooldownMinutes * 60_000L`) and emits `THERMAL_LEFT` or `THERMAL_RIGHT`.
       - Legacy fallback when `clinicalVariables == null` and both temps `> 0f`: checks `abs(left - right) >= config.thermalDeltaWarningC`, increments consecutive count for the warmer foot while resetting the opposite foot to `0`, and fires after `thermalPersistenceCount` consecutive hits + cooldown elapsed.
       - If bilateral data is absent, resets both thermal counters to `0`.
    4. **Pressure rule (per connected foot):** when connected, active stance/unspecified, and `pressure >= config.effectivePressureWarning()`, increments `PRESSURE_LEFT`/`PRESSURE_RIGHT` consecutive count; fires after `pressurePersistenceCount` consecutive hits + `pressureCooldownMinutes` cooldown. Any non-exceeding evaluation resets that foot's counter to `0`.
    5. **Overall status (Rule R5):** `ATTENTION` if any prompt fired; else `NO_DATA` if either foot is disconnected (injects `"NO_DATA"` prompt); else `ALL_CLEAR`.

### Presentation Layer
- **[NotificationsViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/presentation/NotificationsViewModel.kt)** (`@HiltViewModel`)
  - Owns no clinical rules. Collects `thresholdsConfigRepository.config`, `bleManager.leftDeviceState`/`rightDeviceState`, `sensorRepository.getSensorDataFlow()`, and `sensorRepository.getClinicalScoringVariablesFlow()`, calling `recompute()` on every update. Triggers `thresholdsConfigRepository.refresh()` and `observeHistory()` on `init`.
  - Maintains a **3-second hold buffer (`BUFFER_HOLD_DURATION_MS = 3_000L`)** in `activeAttentionPrompts` and `promptHoldUntilMs` with `scheduleHoldCheck()` so transient walking swing dips don't flicker alert cards.
  - Persists each newly active `ATTENTION` prompt to Room via `notificationDataSource.saveNotification(...)` **only once per occurrence** (`!activeAttentionPrompts.containsKey(domainPrompt.id)`).
  - Maps `DomainPrompt` → `GuidancePrompt` via `toUiPrompt()` using calm, action-oriented wording that names the foot and never prints raw sensor numbers; escalates phrasing gently when `isValidSwell` or `riskLevel` is `MEDIUM`/`HIGH`.
- **[NotificationsScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/notifications/presentation/NotificationsScreen.kt)**
  - Displays `NotificationsTopBar` → `HeroStatusCard` (`ALL_CLEAR`, `ATTENTION`, `NO_DATA`) → `WHAT YOU CAN DO` (`GuidanceCard` list with bulleted `actions`) → `RECENT NOTIFICATIONS` (`LazyColumn` capped at `320.dp` height, hidden while empty so no fake history is shown).

---

## 6. `diagnostics/`

Provides doctor- and engineering-facing hardware diagnostics (retaining raw °C, kPa, and RSSI dBm values kept off patient views under Rule R1) plus an on-device Room scenario seeder for testing multi-day clinical logic.

> **Cleanup note:** Unused helper methods in `ClinicalScenarioSeeder` and `ClinicalSeederViewModel` were recently removed. Only the active yesterday-hotspot / normal-baseline / clear helpers remain.

### Data & Domain Layer
- **[DiagnosticsDataSource.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/data/DiagnosticsDataSource.kt)** (`@Singleton`)
  - Defines `InsoleHardwareDiagnostic` (side, MAC address, connection state name, RSSI dBm, live/peak °C, live/peak kPa, step count) and `DeviceStatus` (both diagnostics, `thermalAsymmetryC`, `isBilateralConnected`, `totalSteps`, `walkState`, `batteryNotice`, `firmwareProtocol`, `lastSyncTime`).
  - `getDeviceStatus()`: Reads live states from `InsoleBleManager` (`leftDeviceState`, `rightDeviceState`, `connectedAddressFor`, RSSI looked up from `scannedDevices.value`) and one snapshot from `bleSensorDataSource.sensorDataFlow.firstOrNull()`.
  - Computes bilateral `thermalAsymmetryC` only when both live temperatures are `> 0f`.
  - Honestly reports `batteryNotice = "Not available on hardware"` (TD-13) and `firmwareProtocol = "v2 CSV (12-field)"` (TD-10).
- **[DiagnosticsUseCases.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/domain/DiagnosticsUseCases.kt)**
  - Defines `DiagnosticReport` and `HealthStatus` (`EXCELLENT`, `GOOD`, `FAIR`, `POOR`).
  - `GenerateDiagnosticReportUseCase`:
    - **Signal quality:** `"Unknown (Not Scanned)"` if both RSSIs are `null`; `"Strong Signal (>-65 dBm)"` if both `> -65`; `"Acceptable Signal"` if either `> -80`; else `"Weak Signal (<-80 dBm)"`.
    - **Thermal asymmetry summary:** compares against `SensorConstants.TEMPERATURE_DIFF_WARNING` (`2.2 °C`).
    - **Overall health:** `!isBilateralConnected` → `POOR`; `thermalAsymmetryC >= 2.2 °C` → `FAIR`; both RSSIs `null` or `> -75` → `EXCELLENT`; else `GOOD`.

### Presentation Layer
- **[DiagnosticsViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/DiagnosticsViewModel.kt)** (`@HiltViewModel`)
  - Calls `refreshDiagnostics()` on `init` and on manual refresh, invoking `diagnosticsDataSource.getDeviceStatus()` → `generateDiagnosticReportUseCase(status)`.
- **[DiagnosticsScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/DiagnosticsScreen.kt)**
  - Top bar with back and refresh buttons.
  - Clinical note banner explaining why raw numbers are retained here.
  - Bilateral `InsoleDiagCard` pair (MAC, status, RSSI dBm, live/peak °C, live/peak kPa, steps).
  - `CLINICAL THERMAL ASYMMETRY` card (ΔT formatted to `%.2f °C`, highlighted in `Yellow` at `>= 2.2f`).
  - `HARDWARE & TRANSPORT` card (overall health, signal quality, gait state + steps, payload protocol, battery telemetry notice).
  - Embeds `ClinicalScenarioSeederCard` at the bottom.

### Clinical Verification Seeder (`presentation/seeder/`)
- **[ClinicalScenarioSeeder.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/seeder/ClinicalScenarioSeeder.kt)** (`@Singleton`)
  - Defines `fun interface YesterdayMetricsReloader { fun reloadYesterdayMetrics() }` to notify the live sensor pipeline immediately after mutating Room.
  - `getYesterdayDate()` / `getYesterdayRecordFlow()` target `LocalDate.now().minusDays(1)`.
  - `seedYesterdayHotspot(foot = FootSide.LEFT, asymmetryDeltaC = 2.5f, baselineTempC = 31.0f)`: Inserts a full clean bilateral `DailyFootMetricEntity` with `consecutiveThermalDays = 1`, `sustainedThermalSide = foot.name`, `wearMinutes = 180`, so today's live elevated stream can trigger Day-2 hotspot / valid swell logic immediately.
  - `seedYesterdayBaseline()`: Inserts a normal bilateral baseline (`31.4°C` vs `31.2°C`, `wearMinutes = 200`, `consecutiveThermalDays = 0`, `sustainedThermalSide = null`).
  - `clearYesterdayRecord()`: Deletes yesterday's row and calls `metricsReloader.reloadYesterdayMetrics()`.
- **[ClinicalSeederViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/seeder/ClinicalSeederViewModel.kt)** (`@HiltViewModel`)
  - Observes `seeder.getYesterdayRecordFlow()` and `bleSensorDataSource.clinicalScoringFlow` into `SeederUiState`.
  - Exposes `seedYesterdayLeftHotspot()`, `seedYesterdayRightHotspot()`, `seedYesterdayNormal()`, and `clearSeededYesterday()`.
- **[ClinicalScenarioSeederCard.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/diagnostics/presentation/seeder/ClinicalScenarioSeederCard.kt)**
  - Displays a `"TEST HELPER"` card with yesterday's record summary, consecutive hotspot day count (flags `"DAY-2 TRIGGERED"`), current doctor `RiskLevel` badge (`LOW`/`MEDIUM`/`HIGH` + `"VALID SWELL"`), feedback banner, and 4 action buttons.

---

## 7. `settings/`

Manages patient↔doctor pairing (offline-first with cloud verification), navigation to insole pairing and diagnostics, and 7-day health data export.

### Data Layer
- **[DoctorPairingRemoteSource.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/data/DoctorPairingRemoteSource.kt)** (`@Singleton`)
  - Every call invokes `authService.ensureSession()` first.
  - `linkDoctor(code)`: `POST /v1/pairing/link` with `{"code": code}` → `PairingLinkResponse(linked, doctorName)`.
  - `checkStatus()`: `GET /v1/pairing/status` → `PairingLinkResponse(linked, doctorName)`.
  - `unlink()`: `DELETE /v1/pairing` → `Result<Unit>`.
- **[DoctorPairingStore.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/data/DoctorPairingStore.kt)** (`@Singleton`)
  - Backed by `SharedPreferences` (`"doctor_pairing"`).
  - *Notable detail (demo pre-seed):* On first launch (`!KEY_INITIALIZED`), `init` pre-seeds `code = "4AB79CD2"`, `doctorName = "Dr. Sarah Jenkins, MD"`, and `pairedAt = now - 3 days` so the linked UI state is visible immediately.
  - `save(code, doctorName)`, `getCode()`, `isLinked()`, `getDoctorName()`, `getPairedAt()`, `clear()`.
  - `getOrCreatePatientId()`: Returns a pseudonymous `"PT-..."` ID derived from the pairing code (stripping hyphens) or a persisted 8-char random UUID prefix — never uses real name, email, or account identity.

### Presentation Layer
- **[SettingsViewModel.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/presentation/SettingsViewModel.kt)** (`@HiltViewModel`)
  - Injects `DoctorPairingStore`, `DoctorPairingRemoteSource`, and `DataExportManager`.
  - On `init`: loads cached pairing from `DoctorPairingStore` (formatted as `XXXX-XXXX`), then calls `refreshRemotePairingStatus()`. If the server confirms linked, saves/updates local store; if the server reports not linked while local store is linked, clears local store.
  - `linkDoctor()`: Normalizes input (strips spaces/hyphens, uppercases), validates exactly 8 alphanumeric characters, calls `doctorPairingRemoteSource.linkDoctor(normalized)`, and saves locally on success.
  - `unlinkDoctor()`: Calls remote `unlink()`, clears local store, and reloads UI state.
  - `exportData(context, isJson)`: Uses `DataExportManager` to generate either `diabfoot_batch_<date>.json` (`application/json`) or `diabfoot_report_<date>.csv` (`text/csv`) and launches the Android share sheet via `shareExport(...)`.
- **[SettingsScreen.kt](file:///Users/reza/capstonediabfoot/app/src/main/java/com/project/insole/features/settings/presentation/SettingsScreen.kt)**
  - Sections:
    - **MY DOCTOR**: Shows `DoctorLinkedCard` (doctor name, formatted code, link date, `"Unlink"` with confirmation `AlertDialog`) when linked, or `DoctorLinkCard` (code input + `"Link doctor"` button) when unlinked.
    - **DEVICE**: Navigation cards for **Paired insoles** (`onNavigateToPairing`) and **Hardware & clinical diagnostics** (`onNavigateToDiagnostics`).
    - **HEALTH DATA EXPORT**: `DataExportCard` with **Export JSON** and **Export CSV** buttons.
    - **ALERTS**: Read-only `InfoCard` explaining that thresholds are clinically preset (`2.2°C` persistent difference / sustained high walking pressure).
    - **ABOUT**: Version `"SmartInsole 1.0.0"` and privacy summary.
