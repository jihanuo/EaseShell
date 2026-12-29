"""No user devices. Only run inside the throwaway GitHub Actions AVD."""
from pathlib import Path
from xml.etree import ElementTree
import os
import re
import subprocess
import time

if os.getenv('GITHUB_ACTIONS') != 'true' or os.getenv('ABI') != 'x86_64':
    raise SystemExit('This test requires the isolated CI emulator.')
app = 'dev.easeshell.client'

def adb(*args, timeout=35):
    return subprocess.run(['adb', '-s', 'emulator-5556', *args], check=True,
                          capture_output=True, timeout=timeout, text=True).stdout.strip()

def wait_for(predicate, timeout=40):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if value := predicate():
            return value
        time.sleep(1)
    raise TimeoutError(predicate)

def labels():
    adb('shell', 'uiautomator', 'dump', '/sdcard/ease.xml')
    root = ElementTree.fromstring(adb('exec-out', 'cat', '/sdcard/ease.xml'))
    return {n.get('text') or n.get('content-desc'): n.get('bounds') for n in root.iter('node')
            if n.get('package') == app and (n.get('text') or n.get('content-desc'))}

def locate(*alternatives):
    for label, rect in labels().items():
        if any(term in label for term in alternatives):
            return [int(v) for v in re.findall(r'\d+', rect)]

def tap(*names):
    x, y, r, b = wait_for(lambda: locate(*names))
    adb('shell', 'input', 'tap', str((x+r)//2), str((y+b)//2))

adb('wait-for-device', timeout=150)
wait_for(lambda: adb('shell', 'getprop', 'sys.boot_completed') == '1', timeout=150)
assert adb('shell', 'getprop', 'ro.kernel.qemu') == '1'
adb('shell', 'wm', 'dismiss-keyguard')
apk = next(Path('src-tauri/gen/android/app/build/outputs/apk').rglob('*-debug.apk'))
adb('install', '-t', str(apk), timeout=120)
print('Installed ARM-independent x86_64 debug APK in API 35 AVD', flush=True)
try:
    adb('shell', 'am', 'start', '-W', '-n', app+'/.MainActivity')
    tap('导入 SSH 配置', 'Import SSH config')
    tap('选择 SSH 配置文件', 'Select SSH config')
    wait_for(lambda: 'documentsui' in next((x.lower() for x in adb('shell', 'dumpsys', 'window').splitlines()
                                             if 'mCurrentFocus' in x), ''))
    print('Native Android system document picker took focus', flush=True)
    adb('shell', 'input', 'keyevent', 'KEYCODE_BACK')
    wait_for(lambda: locate('选择 SSH 配置文件', 'Select SSH config'))
    tap('关闭弹窗', 'Close dialog', 'Close')
    wait_for(lambda: locate('添加主机', 'Add host'))
    print('Cancelled document selection and returned to the host list')
except Exception:
    # This emulator has no accounts, files, profiles, or user data.
    print('Available actions:', list(labels())[:16])
    crash = adb('logcat', '-b', 'crash', '-d')
    print(crash[-1800:])
    raise
