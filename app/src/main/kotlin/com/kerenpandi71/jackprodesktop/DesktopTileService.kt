package com.kerenpandi71.jackprodesktop

import android.content.Intent
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import com.kerenpandi71.jackprodesktop.core.SessionState

class DesktopTileService : TileService() {

    override fun onClick() {
        super.onClick()
        if (SessionState.active) {
            SessionState.stop(applicationContext)
        } else {
            val intent = Intent(this, MainActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                .putExtra(MainActivity.EXTRA_AUTOSTART, true)
            startActivityAndCollapseCompat(intent)
        }
        update()
    }

    override fun onStartListening() {
        super.onStartListening()
        update()
    }

    private fun update() {
        val tile = qsTile ?: return
        tile.state = if (SessionState.active) Tile.STATE_ACTIVE else Tile.STATE_INACTIVE
        tile.updateTile()
    }

    private fun startActivityAndCollapseCompat(intent: Intent) {
        if (android.os.Build.VERSION.SDK_INT >= 34) {
            val pending = android.app.PendingIntent.getActivity(
                this, 0, intent,
                android.app.PendingIntent.FLAG_IMMUTABLE
            )
            qsTile?.let { tile ->
                val m = Tile::class.java.getMethod(
                    "startActivityAndCollapse", android.app.PendingIntent::class.java
                )
                m.invoke(tile, pending)
            }
        } else {
            @Suppress("DEPRECATION")
            startActivityAndCollapse(intent)
        }
    }
}
