package com.waves.app

import android.app.Activity
import android.content.Intent
import android.graphics.Color
import android.media.MediaPlayer
import android.net.Uri
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    private var player: MediaPlayer? = null
    private lateinit var status: TextView
    private lateinit var toggle: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val logo = ImageView(this).apply { setImageResource(R.drawable.logo) }
        status = TextView(this).apply {
            text = "Choose a song"
            gravity = Gravity.CENTER
            textSize = 18f
            setTextColor(Color.WHITE)
        }
        val pick = Button(this).apply {
            text = "Open music file"
            setOnClickListener {
                val intent = Intent(Intent.ACTION_OPEN_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("audio/*")
                startActivityForResult(intent, 1)
            }
        }
        toggle = Button(this).apply {
            text = "Play / Pause"
            isEnabled = false
            setOnClickListener { player?.let { if (it.isPlaying) it.pause() else it.start() } }
        }
        setContentView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setGravity(Gravity.CENTER)
            setPadding(48, 48, 48, 48)
            setBackgroundColor(Color.rgb(18, 18, 24))
            addView(logo, 500, 500)
            addView(status)
            addView(pick)
            addView(toggle)
        })
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        val uri = data?.data ?: return
        if (requestCode == 1 && resultCode == RESULT_OK) play(uri)
    }

    private fun play(uri: Uri) {
        player?.release()
        toggle.isEnabled = false
        status.text = "Loading..."
        val next = MediaPlayer()
        player = next
        next.setOnPreparedListener {
            status.text = "Ready"
            toggle.isEnabled = true
            it.start()
        }
        next.setOnErrorListener { _, _, _ -> fail(); true }
        try {
            next.setDataSource(this, uri)
            next.prepareAsync()
        } catch (e: Exception) {
            fail()
        }
    }

    private fun fail() {
        status.text = "Can't play that file"
        toggle.isEnabled = false
    }

    override fun onDestroy() {
        player?.release()
        player = null
        super.onDestroy()
    }
}
