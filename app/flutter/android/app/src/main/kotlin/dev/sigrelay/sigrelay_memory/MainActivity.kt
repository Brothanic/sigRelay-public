package dev.sigrelay.sigrelay_memory

import android.content.Context
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine

class MainActivity : FlutterActivity() {
    private external fun nativeInit(context: Context): Int
    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        // Context and JavaVM stay native. Dart uses the C ABI exclusively.
        System.loadLibrary("sigrelay_native")
        nativeInit(applicationContext)
        super.configureFlutterEngine(flutterEngine)
    }
}
