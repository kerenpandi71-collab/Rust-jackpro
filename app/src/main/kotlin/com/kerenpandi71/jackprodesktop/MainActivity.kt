package com.kerenpandi71.jackprodesktop

import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.hardware.display.DisplayManager
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.util.DisplayMetrics
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import android.widget.Toast
import com.kerenpandi71.jackprodesktop.core.AppLauncher
import com.kerenpandi71.jackprodesktop.core.OperationLog
import com.kerenpandi71.jackprodesktop.core.SessionState
import com.kerenpandi71.jackprodesktop.core.Workspace
import com.kerenpandi71.jackprodesktop.core.ShizukuShell
import com.kerenpandi71.jackprodesktop.core.WorkspaceStore
import com.kerenpandi71.jackprodesktop.shell.DesktopOverlayService
import rikka.shizuku.Shizuku

class MainActivity : android.app.Activity() {

    companion object {
        const val EXTRA_AUTOSTART = "autostart"
        private const val SHIZUKU_REQ = 9001
    }

    private data class Preset(val label: String, val w: Int, val h: Int, val dpi: Int)

    private val presets = listOf(
        Preset("1280 x 720 - 120 dpi", 1280, 720, 120),
        Preset("1600 x 900 - 160 dpi", 1600, 900, 160),
        Preset("1920 x 1080 - 180 dpi", 1920, 1080, 180),
        Preset("2560 x 1440 - 240 dpi", 2560, 1440, 240),
        Preset("Ikut layar HP", 0, 0, 0)
    )

    private lateinit var statusText: TextView
    private lateinit var shizukuText: TextView
    private lateinit var startButton: Button
    private lateinit var freeformButton: Button
    private lateinit var workspaceButton: Button
    private lateinit var diagButton: Button
    private lateinit var presetSpinner: Spinner
    private var pendingStart = false


    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        com.kerenpandi71.jackprodesktop.core.HiddenApi.ensure()
        keepScreenOn()
        buildUi()
        registerShizukuListeners()
        pendingStart = intent?.getBooleanExtra(EXTRA_AUTOSTART, false) == true
        refreshStatus()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        if (intent.getBooleanExtra(EXTRA_AUTOSTART, false)) {
            pendingStart = true
            maybeStart()
        }
    }

    override fun onResume() {
        super.onResume()
        refreshStatus()
        maybeStart()
    }

    override fun onPause() {
        super.onPause()
    }

    override fun onDestroy() {
        unregisterShizukuListeners()
        super.onDestroy()
    }

    private fun keepScreenOn() {
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    private fun buildUi() {
        val root = ScrollView(this)
        val col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(28), dp(20), dp(28))
        }
        root.addView(
            col,
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.WRAP_CONTENT
        )

        val title = TextView(this).apply {
            text = "JackPro Desktop"
            textSize = 26f
            setTextColor(Color.WHITE)
        }
        col.addView(title)
        col.addView(
            TextView(this).apply {
                text = "Desktop Android memanfaatkan virtual display"
                textSize = 14f
                setTextColor(Color.argb(180, 255, 255, 255))
            }
        )

        fun spacer(h: Int) = col.addView(View(this), ViewGroup.LayoutParams.MATCH_PARENT, dp(h))

        spacer(18)
        statusText = TextView(this).apply {
            textSize = 15f
            setTextColor(Color.argb(220, 180, 255, 200))
        }
        col.addView(statusText)

        spacer(14)
        col.addView(
            TextView(this).apply {
                text = "Resolusi & densitas virtual display"
                textSize = 13f
                setTextColor(Color.argb(160, 255, 255, 255))
            }
        )
        presetSpinner = Spinner(this).apply {
            adapter = ArrayAdapter(
                this@MainActivity,
                android.R.layout.simple_spinner_dropdown_item,
                presets.map { it.label }
            )
            setSelection(1)
        }
        col.addView(presetSpinner)

        startButton = Button(this).apply {
            text = "MULAI SESI"
            setBackgroundColor(Color.rgb(30, 130, 80))
        }
        col.addView(startButton)
        startButton.setOnClickListener {
            if (SessionState.active) stopSession() else startSession()
        }

        freeformButton = Button(this).apply { text = "Aktifkan Freeform/Mode Desktop (Shizuku)" }
        col.addView(freeformButton)
        freeformButton.setOnClickListener {
            val log = SessionState.applyFreeform()
            AlertDialog.Builder(this)
                .setTitle("Freeform / Desktop Mode")
                .setMessage(log.joinToString("\n"))
                .setPositiveButton("OK", null)
                .show()
        }

        spacer(6)
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        workspaceButton = Button(this).apply { text = "Workspace" }
        diagButton = Button(this).apply { text = "Diagnostik" }
        row.addView(workspaceButton, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        row.addView(diagButton, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        col.addView(row)
        workspaceButton.setOnClickListener { showWorkspaceDialog() }
        diagButton.setOnClickListener { showDiagnostics() }

        spacer(14)
        shizukuText = TextView(this).apply { textSize = 14f }
        col.addView(shizukuText)
        val shizukuButton = Button(this).apply { text = "Minta izin Shizuku" }
        col.addView(shizukuButton)
        shizukuButton.setOnClickListener { requestShizuku(SHIZUKU_REQ) }

        val accButton = Button(this).apply { text = "🖥 OVERLAY PENUH (Aksesibilitas)" }
        col.addView(accButton)
        accButton.setOnClickListener { toggleAccessibilityOverlay() }

        setContentView(root)
    }


    private fun maybeStart() {
        if (!pendingStart || SessionState.active) return
        pendingStart = false
        startSession()
    }

    private fun startSession() {
        val preset = presets[presetSpinner.selectedItemPosition]
        val metrics = DisplayMetrics()
        windowManager.defaultDisplay.getRealMetrics(metrics)
        val w = if (preset.w > 0) preset.w else metrics.widthPixels
        val h = if (preset.h > 0) preset.h else metrics.heightPixels
        val d = if (preset.dpi > 0) preset.dpi else metrics.densityDpi
        val err = SessionState.startSession(this, w, h, d)
        if (err != null) {
            Toast.makeText(this, err, Toast.LENGTH_LONG).show()
        } else {
            val logs = SessionState.applyFreeform()
            val svc = Intent(this, DesktopSessionService::class.java)
            if (Build.VERSION.SDK_INT >= 26) startForegroundService(svc) else startService(svc)
            Toast.makeText(
                this,
                "Memulai desktop…\n" +
                    logs.joinToString("\n"),
                Toast.LENGTH_LONG
            ).show()
        }
        refreshStatus()
    }

    private fun stopSession() {
        SessionState.stop(this)
        stopService(Intent(this, DesktopSessionService::class.java))
        refreshStatus()
    }

    fun refreshStatus() {
        val sessionStatus = if (SessionState.active) {
            "AKTIF - display ${SessionState.displayId} " +
                "(${SessionState.width}x${SessionState.height} @${SessionState.density}dpi)"
        } else {
            "Tidak aktif"
        }
        statusText.text = "Sesi: $sessionStatus"
        shizukuText.text = buildString {
            append("Shizuku: ")
            append(
                when {
                    ShizukuShell.binderAlive() && ShizukuShell.granted() -> "terhubung (izin OK)"
                    ShizukuShell.binderAlive() -> "berjalan, izin belum diberikan"
                    else -> "tidak terhubung (jalankan Shizuku app / ADB)"
                }
            )
        }
        startButton.text = if (SessionState.active) "HENTIKAN SESI" else "MULAI SESI"
    }

    private fun toggleAccessibilityOverlay() {
        val svc = DesktopOverlayService.instance
        if (svc == null) {
            Toast.makeText(
                this,
                "Aktifkan 'JackPro Overlay (Desktop Layar Penuh)' di Pengaturan Aksesibilitas",
                Toast.LENGTH_LONG
            ).show()
            startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
            return
        }
        if (DesktopOverlayService.shown) {
            svc.hideOverlay()
            return
        }
        svc.showOverlay()
    }

    private fun showDiagnostics() {
        val dm = getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
        val sb = StringBuilder()
        sb.append("=== DISPLAYS ===\n")
        for (d in dm.displays) {
            val m = DisplayMetrics()
            @Suppress("DEPRECATION")
            d.getRealMetrics(m)
            sb.append("#${d.displayId} ${d.name} ${m.widthPixels}x${m.heightPixels}")
                .append(" flags=0x${Integer.toHexString(d.flags)}\n")
        }
        sb.append("\n=== SESI ===\n")
        sb.append("displayId=${SessionState.displayId} mirror=${SessionState.mirror != null}\n")
        sb.append("injector direct=${SessionState.injector?.directAvailable()}\n")
        sb.append("\n=== SHIZUKU ===\n")
        sb.append("binder=${ShizukuShell.binderAlive()} granted=${ShizukuShell.granted()}\n")
        sb.append("\n=== LOG ===\n")
        sb.append(OperationLog.dump())
        val text = sb.toString()
        AlertDialog.Builder(this)
            .setTitle("Diagnostik")
            .setMessage(text)
            .setPositiveButton("OK", null)
            .setNeutralButton("Copy") { _, _ ->
                val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager
                clipboard.setPrimaryClip(
                    android.content.ClipData.newPlainText("JackPro diagnostik", text)
                )
                Toast.makeText(this, "Diagnostik dicopy", Toast.LENGTH_SHORT).show()
            }
            .setNegativeButton("Hapus Log") { _, _ ->
                OperationLog.clear()
                Toast.makeText(this, "Log dihapus", Toast.LENGTH_SHORT).show()
            }
            .show()
    }

    private fun showWorkspaceDialog() {
        val store = WorkspaceStore(this)
        val saved = store.list()
        val items = mutableListOf("Simpan workspace sekarang...")
        items.addAll(saved.map { "Muat: ${it.name} (${it.apps.size} app)" })
        if (saved.isNotEmpty()) items.add("Hapus workspace terakhir")
        AlertDialog.Builder(this)
            .setTitle("Workspace")
            .setItems(items.toTypedArray()) { _, which ->
                when {
                    which == 0 -> promptSaveWorkspace(store)
                    which == items.size - 1 && saved.isNotEmpty() -> {
                        store.delete(saved.last().name)
                        Toast.makeText(this, "Dihapus", Toast.LENGTH_SHORT).show()
                    }
                    else -> {
                        val ws = saved[which - 1]
                        restoreWorkspace(store, ws)
                    }
                }
            }
            .show()
    }

    private fun promptSaveWorkspace(store: WorkspaceStore) {
        val input = EditText(this).apply { hint = "Nama workspace" }
        AlertDialog.Builder(this)
            .setTitle("Simpan workspace")
            .setView(input)
            .setPositiveButton("Simpan") { _, _ ->
                val keys = SessionState.launchedApps.map { it.key }
                val ok = store.save(input.text.toString(), keys)
                Toast.makeText(
                    this,
                    if (ok) "Tersimpan (${keys.size} app)" else "Gagal simpan",
                    Toast.LENGTH_SHORT
                ).show()
            }
            .setNegativeButton("Batal", null)
            .show()
    }

    private fun restoreWorkspace(store: WorkspaceStore, ws: Workspace) {
        if (!SessionState.active) {
            Toast.makeText(this, "Sesi belum aktif", Toast.LENGTH_SHORT).show()
            return
        }
        var launched = 0
        val all = AppLauncher.launchables(this)
        for (key in ws.apps) {
            val app = all.firstOrNull { it.key == key } ?: continue
            val err = AppLauncher.launch(this, SessionState.displayId, app)
            if (err == null) {
                launched++
                if (SessionState.launchedApps.none { it.key == app.key }) {
                    SessionState.launchedApps.add(0, app)
                }
            }
        }
        Toast.makeText(this, "Workspace '${ws.name}': $launched app diluncurkan", Toast.LENGTH_SHORT).show()
    }

    private fun requestShizuku(requestCode: Int) {
        if (ShizukuShell.binderAlive()) {
            if (Shizuku.checkSelfPermission() == PackageManager.PERMISSION_GRANTED) {
                Toast.makeText(this, "Shizuku sudah diizinkan", Toast.LENGTH_SHORT).show()
            } else {
                Shizuku.requestPermission(requestCode)
            }
        } else {
            Toast.makeText(
                this,
                "Shizuku tidak jalan. Buka app Shizuku (start via ADB wireless / root).",
                Toast.LENGTH_LONG
            ).show()
        }
        refreshStatus()
    }

    private val onBinderReceived = Shizuku.OnBinderReceivedListener {
        runOnUiThread { refreshStatus() }
    }
    private val onBinderDead = Shizuku.OnBinderDeadListener {
        runOnUiThread { refreshStatus() }
    }
    private val onPermissionResult = Shizuku.OnRequestPermissionResultListener { requestCode, grantResult ->
        if (requestCode == SHIZUKU_REQ) {
            runOnUiThread {
                Toast.makeText(
                    this,
                    if (grantResult == PackageManager.PERMISSION_GRANTED) "Shizuku diizinkan" else "Izin Shizuku ditolak",
                    Toast.LENGTH_SHORT
                ).show()
                refreshStatus()
            }
        }
    }

    private fun registerShizukuListeners() {
        Shizuku.addBinderReceivedListenerSticky(onBinderReceived)
        Shizuku.addBinderDeadListener(onBinderDead)
        Shizuku.addRequestPermissionResultListener(onPermissionResult)
    }

    private fun unregisterShizukuListeners() {
        try {
            Shizuku.removeBinderReceivedListener(onBinderReceived)
            Shizuku.removeBinderDeadListener(onBinderDead)
            Shizuku.removeRequestPermissionResultListener(onPermissionResult)
        } catch (t: Throwable) {
        }
    }
}
