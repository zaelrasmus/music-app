package com.kiza2.musicapp.ui

import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import com.kiza2.musicapp.R
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * A track's artwork from the cover store, `<coverDir>/<coverKey>` (T11,
 * T13), decoded off the main thread at the size drawn. A note icon while
 * there is none, or while it loads.
 */
@Composable
internal fun Cover(coverDir: File?, coverKey: String?, size: Dp, modifier: Modifier = Modifier) {
    val file = if (coverDir != null && coverKey != null) File(coverDir, coverKey) else null
    val sizePx = with(LocalDensity.current) { size.roundToPx() }
    // Keyed by file: another track never shows the last one's art.
    val bitmap by produceState<ImageBitmap?>(null, file, sizePx) {
        value = file?.let { withContext(Dispatchers.IO) { CoverCache.load(it, sizePx) } }
    }
    Box(
        modifier
            .size(size)
            .clip(RoundedCornerShape(size / 12))
            .background(MaterialTheme.colorScheme.surfaceVariant),
        contentAlignment = Alignment.Center,
    ) {
        val image = bitmap
        if (image != null) {
            Image(
                image,
                contentDescription = stringResource(R.string.cd_artwork),
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Icon(
                painterResource(R.drawable.ic_music_note),
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(size / 2),
            )
        }
    }
}

private object CoverCache {
    private val decoded = LruCache<String, ImageBitmap>(48)

    /** Null if the file is missing or not an image. */
    fun load(file: File, sizePx: Int): ImageBitmap? {
        val key = "${file.path}@$sizePx"
        decoded.get(key)?.let { return it }
        if (!file.isFile) return null
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.path, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
        var sample = 1
        while (bounds.outWidth / (sample * 2) >= sizePx && bounds.outHeight / (sample * 2) >= sizePx) sample *= 2
        val bitmap = BitmapFactory.decodeFile(file.path, BitmapFactory.Options().apply { inSampleSize = sample })
            ?: return null
        return bitmap.asImageBitmap().also { decoded.put(key, it) }
    }
}
