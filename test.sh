mkdir -p out
adb install -g android/app/build/outputs/apk/debug/app-debug.apk
python3 -c "import wave;w=wave.open('t.wav','wb');w.setparams((1,2,8000,0,'NONE',''));w.writeframes(bytes(160000))"
adb push t.wav /sdcard/Music/Test-Song.wav
adb logcat -c
adb shell am start -n com.waves.app/.MainActivity
sleep 60
adb shell input tap 141 239
sleep 15
adb exec-out screencap -p > out/screen.png
adb shell pidof com.waves.app > out/pid.txt
adb logcat -d | grep -E ' waves|AndroidRuntime|F DEBUG|wgpu|RustStd' | tail -30 > out/log.txt
true
