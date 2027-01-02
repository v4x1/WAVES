package com.waves.app

import android.app.NativeActivity
import android.os.Build
import android.os.Bundle

/** The app itself is Rust (rust/src/lib.rs). This only asks for audio access. */
class MainActivity : NativeActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val permission = if (Build.VERSION.SDK_INT >= 33) "android.permission.READ_MEDIA_AUDIO"
            else "android.permission.READ_EXTERNAL_STORAGE"
        requestPermissions(arrayOf(permission), 1)
    }
}
