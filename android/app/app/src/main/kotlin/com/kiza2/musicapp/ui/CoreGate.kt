package com.kiza2.musicapp.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R

/**
 * Shows [content] once the core is built ([CoreHost.services]); until then
 * a spinner, or the reason it could not start. The screens offer nothing to
 * press before that, so none of them sends a call the host would drop.
 */
@Composable
internal fun CoreGate(host: CoreHost, content: @Composable (CoreServices) -> Unit) {
    val services by host.services.collectAsStateWithLifecycle()
    val startupError by host.startupError.collectAsStateWithLifecycle()
    val ready = services
    when {
        startupError != null -> Message(stringResource(R.string.core_startup_failed, startupError ?: ""))
        ready == null ->
            Column(
                Modifier.fillMaxSize(),
                verticalArrangement = Arrangement.Center,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                CircularProgressIndicator()
                Text(stringResource(R.string.core_starting), modifier = Modifier.padding(top = 16.dp))
            }
        else -> content(ready)
    }
}

@Composable
internal fun Message(text: String, color: Color = MaterialTheme.colorScheme.onSurfaceVariant) {
    Box(Modifier.fillMaxSize().padding(32.dp), contentAlignment = Alignment.Center) {
        Text(text, style = MaterialTheme.typography.bodyLarge, color = color, textAlign = TextAlign.Center)
    }
}
