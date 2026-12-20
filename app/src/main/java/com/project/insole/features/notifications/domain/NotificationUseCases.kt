package com.project.insole.features.notifications.domain

/**
 * Pure Kotlin domain use cases for notification management.
 * No Android or BLE dependencies - only business logic.
 */

data class NotificationSummary(
    val id: String,
    val title: String,
    val message: String,
    val type: String,  // "PRESSURE", "BATTERY", "CONNECTION", "TEMPERATURE"
    val timestamp: Long,
    val read: Boolean = false
)
