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

def nodes():
    # On the first WebView layout the AVD may evict the UI automation
    # process. Retry only the read, never repeat a tap or a transfer.
    for attempt in range(4):
        try:
            adb('shell', 'uiautomator', 'dump', '/sdcard/ease.xml')
            return list(ElementTree.fromstring(adb('exec-out', 'cat', '/sdcard/ease.xml')).iter('node'))
        except (subprocess.SubprocessError, ElementTree.ParseError):
            if attempt == 3:
                raise
            time.sleep(2)

def describe():
    # All labels are from this clean AVD and disposable, generated documents.
    print('Focused Android surface:', next((x for x in adb('shell', 'dumpsys', 'window').splitlines()
                                          if 'mCurrentFocus' in x), 'unknown'))
    controls = nodes()
    print('Visible packages:', {n.get('package') for n in controls})
    print('Visible controls:', [(n.get('text') or n.get('content-desc'), n.get('bounds')) for n in controls
          if n.get('password') != 'true' and (n.get('text') or n.get('content-desc'))
          and (n.get('class') or '').endswith(('Button','TextView'))][:22])

def labels(system=False):
    return {n.get('text') or n.get('content-desc'): n.get('bounds') for n in nodes()
            if ((system and 'documentsui' in n.get('package', '')) or (not system and n.get('package') == app))
            and n.get('password') != 'true' and (n.get('text') or n.get('content-desc'))}

def locate(*alternatives, system=False, exact=False):
    for label, rect in labels(system).items():
        if any((term.casefold() == label.casefold() if exact else term.casefold() in label.casefold())
               for term in alternatives):
            bounds = [int(v) for v in re.findall(r'-?\d+', rect)]
            if len(bounds) == 4 and bounds[2] > bounds[0] >= 0 and bounds[3] > bounds[1] >= 0:
                return bounds

def tap(*names, system=False, exact=False):
    # The accessibility tree can report the new page before WebView applies
    # its final insets. Wait for two matching layouts, then send a single tap.
    previous = None
    def settled():
        nonlocal previous
        current = locate(*names, system=system, exact=exact)
        unchanged = current and current == previous
        previous = current
        return current if unchanged else None
    x, y, r, b = wait_for(settled, timeout=60)
    print('Tap', names[-1], x, y, r, b)
    adb('shell', 'input', 'tap', str((x+r)//2), str((y+b)//2))

def choose_document(name):
    wait_for(lambda: labels(True))
    if not locate(name, system=True):
        tap('Show roots', 'Show navigation drawer', system=True)
        tap('Downloads', system=True, exact=True)
    # Tapping a thumbnail in grid mode opens the Android preview chooser.
    # Select the row's text view instead, just as a user would tap its name.
    if locate('List view',system=True,exact=True):
        tap('List view',system=True,exact=True)
    def document_title():
        options=[n for n in nodes() if 'documentsui' in n.get('package','')
                 and name in (n.get('text','') or n.get('content-desc',''))]
        for n in sorted(options,key=lambda n:n.get('class')!='android.widget.TextView'):
            print('Document',n.get('class'),n.get('resource-id'),n.get('bounds'))
            return [int(v) for v in re.findall(r'\d+',n.get('bounds'))]
    x,y,right,bottom=wait_for(document_title)
    adb('shell','input','tap',str((x+right)//2),str((y+bottom)//2))
    time.sleep(1)
    if 'ResolverActivity' in next((x for x in adb('shell','dumpsys','window').splitlines()
                                  if 'mCurrentFocus' in x),''):
        back()
        x,y,right,bottom=wait_for(document_title)
        point=[str((x+right)//2),str((y+bottom)//2)]
        adb('shell','input','swipe',*point,*point,'850')
    if locate('Open',system=True,exact=True):
        tap('Open',system=True,exact=True)
    describe()

def back():
    adb('shell', 'input', 'keyevent', 'KEYCODE_BACK')

def write_document(name, content):
    path = Path(os.environ['EASE_TMP']) / name
    path.write_bytes(content)
    adb('push', str(path), '/sdcard/Download/' + name)
    adb('shell', 'am', 'broadcast', '-a', 'android.intent.action.MEDIA_SCANNER_SCAN_FILE',
        '-d', 'file:///storage/emulated/0/Download/' + name)

def verify_settings():
    tap('设置', 'Settings', exact=True)
    tap('连接与会话', 'Connections', exact=True)
    wait_for(lambda: locate('默认认证方式', 'Default authentication'))
    back()
    tap('终端', 'Terminal', exact=True)
    wait_for(lambda: locate('终端预览', 'Terminal preview', 'demo@dev'))
    back()
    wait_for(lambda: locate('连接与会话', 'Connections', exact=True))
    print('Verified Android settings, terminal preview and native Back navigation')
    # Prove a real change reaches SQLite. This is a fresh AVD and we have
    # not imported any host or started a transfer at this point.
    tap('English', exact=True)
    wait_for(lambda: locate('Connections', exact=True))
    tap('Hosts', exact=True)
    wait_for(lambda: locate('Add host', exact=True))
    adb('shell', 'am', 'force-stop', app)
    adb('shell', 'am', 'start', '-W', '-n', app+'/.MainActivity')
    wait_for(lambda: locate('Add host', exact=True))
    tap('Settings', exact=True)
    wait_for(lambda: locate('Connections', exact=True))
    tap('简体中文', exact=True)
    wait_for(lambda: locate('连接与会话', exact=True))
    tap('主机', exact=True)
    wait_for(lambda: locate('添加主机', exact=True))
    print('Verified Android language persistence after process restart and a live switch back to Chinese')

def save_document():
    seen=set()
    def save():
        controls=nodes()
        visible=[n.get('text') or n.get('content-desc') for n in controls
                 if n.get('password') != 'true' and (n.get('text') or n.get('content-desc'))]
        summary=' | '.join(visible)[:700]
        if summary not in seen and len(seen)<5:
            print('Save surface:', summary)
            seen.add(summary)
        for n in controls:
            if 'documentsui' not in n.get('package',''):
                continue
            if (n.get('resource-id','').endswith(':id/button1') or
                (n.get('text') or n.get('content-desc') or '').casefold() in ('save', '保存')):
                if n.get('enabled') == 'true':
                    return [int(v) for v in re.findall(r'\d+', n.get('bounds'))]
    try:
        x,y,r,b=wait_for(save, timeout=45)
    except TimeoutError:
        if locate('返回列表', 'Back to list'):
            tap('返回列表', 'Back to list')
            tap('传输', 'Transfers', exact=True)
            print('Android transfer results:', list(labels())[:26])
        raise
    adb('shell','input','tap',str((x+r)//2),str((y+b)//2))

def verify_sftp():
    port = os.environ['EASE_PORT']
    adb('reverse', 'tcp:24022', 'tcp:' + port)
    remote = Path(os.environ['EASE_TMP']) / 'remote'
    write_document('ease-ssh.txt', b'Host Pocket\n    HostName 127.0.0.1\n    User demo\n    Port 24022\n')
    data = 'From Android \u00b7 \u6587\u4ef6\n'.encode()
    write_document('ease-upload.txt', data)
    tap('导入 SSH 配置', 'Import SSH config')
    tap('选择 SSH 配置文件', 'Select SSH config')
    choose_document('ease-ssh.txt')
    tap('导入 1 台主机', 'Import 1 host')
    tap('打开 Pocket 文件', 'Open files for Pocket')
    # No accounts on this AVD. Only the one-time loopback fixture is reachable on the reverse port.
    def prompt():
        for n in nodes():
            if n.get('package') == app and n.get('password') == 'true' and n.get('class') == 'android.widget.EditText':
                return [int(v) for v in re.findall(r'\d+', n.get('bounds'))]
    x, y, r, b = wait_for(prompt)
    adb('shell', 'input', 'tap', str((x+r)//2), str((y+b)//2))
    wait_for(lambda: any(n.get('focused') == 'true' and n.get('password') == 'true' for n in nodes()))
    pw = os.environ['EASE_PASSWORD']
    assert re.fullmatch('[0-9]{40}', pw)
    # Do not echo the generated fixture value, even on subprocess failure.
    try:
        adb('shell', 'input', 'keycombination', 'KEYCODE_CTRL_LEFT', 'KEYCODE_A')
        adb('shell', 'input', 'keyevent', 'KEYCODE_DEL')
        for start in range(0, len(pw), 10):
            adb('shell', 'input', 'keyevent', *['KEYCODE_' + d for d in pw[start:start+10]])
    except subprocess.SubprocessError:
        raise RuntimeError('Failed to enter loopback test input') from None
    time.sleep(1)
    for n in nodes():
        if n.get('password') == 'true' and n.get('class') == 'android.widget.EditText':
            print('Synthetic password field length', len(n.get('text', '')), 'of', len(pw))
    if 'mInputShown=true' in adb('shell', 'dumpsys', 'input_method'):
        back()
    tap('信任并连接', 'Trust and connect')
    wait_for(lambda: locate('welcome.txt'))
    print('Imported a host, established SFTP and listed the loopback folder')
    tap('上传', 'Upload', exact=True)
    choose_document('ease-upload.txt')
    wait_for(lambda: locate('ease-upload.txt'))
    tap('上传', 'Upload', exact=True)
    wait_for(lambda: (remote / 'ease-upload.txt').exists())
    assert (remote / 'ease-upload.txt').read_bytes() == data
    print('Verified the exact file content uploaded via ACTION_OPEN_DOCUMENT')
    tap('welcome.txt')
    tap('保存到设备', 'Save to device')
    wait_for(lambda: locate('下载自', 'Download from'))
    tap('下载', 'Download', exact=True)
    save_document()
    wait_for(lambda: 'welcome.txt' in adb('shell', 'ls', '/sdcard/Download'))
    wait_for(lambda: adb('exec-out', 'cat', '/sdcard/Download/welcome.txt') == 'EaseShell')
    print('Verified the downloaded bytes via ACTION_CREATE_DOCUMENT')
    tap('终端', 'Terminal', exact=True)
    wait_for(lambda: locate('Tab', exact=True))
    tap('文件', 'Files', exact=True)
    wait_for(lambda: locate('welcome.txt'))
    tap('welcome.txt 的操作', 'Actions for welcome.txt')
    wait_for(lambda: locate('保存到设备', 'Save to device'))
    back()
    wait_for(lambda: locate('上传', 'Upload', exact=True) or locate('选中项操作','Selection actions'))
    print('Switched between terminal and files and dismissed the file action sheet with Back')

adb('wait-for-device', timeout=150)
wait_for(lambda: adb('shell', 'getprop', 'sys.boot_completed') == '1', timeout=150)
assert adb('shell', 'getprop', 'ro.kernel.qemu') == '1'
adb('shell', 'wm', 'dismiss-keyguard')
adb('shell', 'svc', 'power', 'stayon', 'true')
adb('shell', 'settings', 'put', 'system', 'screen_off_timeout', '3600000')
for setting in ('window_animation_scale','transition_animation_scale','animator_duration_scale'):
    adb('shell', 'settings', 'put', 'global', setting, '0')
adb('shell', 'settings', 'put', 'secure', 'show_ime_with_hard_keyboard', '0')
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
    verify_settings()
    verify_sftp()
except Exception:
    # This emulator has no accounts, files, profiles, or user data.
    describe()
    print('Available actions:', list(labels())[:32], list(labels(True))[:20])
    crash = adb('logcat', '-b', 'crash', '-d')
    print(crash[-1800:])
    raise
finally:
    # Close this disposable client's sessions before the parent fixture joins
    # the SSH listeners. No user Android device can run this driver.
    for args in [('shell', 'am', 'force-stop', app), ('reverse', '--remove', 'tcp:24022')]:
        try:
            adb(*args, timeout=8)
        except subprocess.SubprocessError:
            print('AVD session already closed or unavailable')
