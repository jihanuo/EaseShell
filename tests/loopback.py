"""Isolated loopback SSH protocol fixture. No system accounts or shell execution."""
import asyncio, asyncssh, secrets, tempfile, sys, hashlib, stat, os, subprocess
from pathlib import Path

async def main():
    # AVD input uses a virtual keyboard. Avoid layout dependent shift keys.
    avd = os.getenv('GITHUB_ACTIONS') == 'true' and os.getenv('ABI') == 'x86_64'
    password = (''.join(secrets.choice('0123456789') for _ in range(40)) if avd
                else secrets.token_urlsafe(20))
    host_key = asyncssh.generate_private_key("ssh-ed25519")
    test_key = asyncssh.generate_private_key("ssh-ed25519")
    class Server(asyncssh.SSHServer):
        def connection_requested(self, dest_host, dest_port, orig_host, orig_port):
            return dest_host == '127.0.0.1' and dest_port == listener.get_port()
        def password_auth_supported(self): return True
        def public_key_auth_supported(self): return True
        def validate_password(self, user, candidate):
            if avd:
                print('AVD input length at loopback', len(candidate), 'correct fixture user', user == 'demo', flush=True)
            return user == 'demo' and secrets.compare_digest(candidate.encode(), password.encode())
        def validate_public_key(self, user, key):
            return user == 'demo' and key == test_key.convert_to_public()

    batch_requests = {'lstat': 0, 'open': 0}

    class TestFiles(asyncssh.SFTPServer):
        async def scandir(self, path):
            # Hold the first READDIR on this channel until the UI has already
            # reached a different directory. Other channels must stay usable.
            gated = path == b'/many' and (Path(tmp) / 'hold-listing').is_file()
            count = 0
            try:
                if gated:
                    (Path(tmp) / 'listing-in-flight').touch()
                    for _ in range(750):
                        if (Path(tmp) / 'resume-listing').is_file():
                            break
                        await asyncio.sleep(.02)
                async for entry in super().scandir(path):
                    count += 1
                    yield entry
            finally:
                if gated:
                    marker = Path(tmp) / 'listing-count.tmp'
                    marker.write_text(str(count), encoding='ascii')
                    marker.rename(Path(tmp) / 'listing-count')

        def open(self, path, pflags, attrs):
            if path.startswith(b'/batch/item-'):
                batch_requests['open'] += 1
            if (root / 'deny-child').is_file() and path.startswith(b'/restricted/'):
                raise asyncssh.SFTPPermissionDenied('Test directory is read-only')
            return super().open(path, pflags, attrs)

        def lstat(self, path):
            if path.startswith(b'/batch/item-'):
                batch_requests['lstat'] += 1
            if path == b'/scan-change/item.txt':
                # Same size, but the server reports a different time after the read.
                self.scan_change = getattr(self, 'scan_change', 0) + 1
                return asyncssh.SFTPAttrs(permissions=stat.S_IFREG | 0o644, size=3,
                                          atime=10, mtime=10 + self.scan_change)
            # Emulate link metadata even when Windows disallows creating symlinks.
            if path == b'/linked/alias' and (root / 'simulate-link').is_file():
                return asyncssh.SFTPAttrs(permissions=stat.S_IFLNK | 0o777, size=1)
            modes = {b'/special/link': stat.S_IFLNK, b'/special/socket': stat.S_IFSOCK,
                     b'/special/device': stat.S_IFBLK, b'/special/pipe': stat.S_IFIFO}
            if path in modes and (root / 'simulate-special').is_file():
                return asyncssh.SFTPAttrs(permissions=modes[path] | 0o644, size=1)
            return super().lstat(path)

        def rename(self, oldpath, newpath):
            if oldpath.endswith(b'.part') and (root / 'reject-publish').exists():
                raise asyncssh.SFTPFailure('Simulated publish failure')
            return super().rename(oldpath, newpath)

        def read(self, file_obj, offset, size):
            if offset >= 65536 and (root / 'interrupt-download').exists():
                self.channel.get_connection().abort()
                raise asyncssh.SFTPFailure('Interrupted download')
            return super().read(file_obj, offset, size)

        def write(self, file_obj, offset, data):
            if len(sys.argv) > 1 and offset >= 65536:
                if (root / 'full').is_file():
                    raise asyncssh.SFTPFailure('Simulated no space left')
                if (root / 'offline').is_file():
                    self.channel.get_connection().abort()
                    raise asyncssh.SFTPFailure('Simulated disconnect')
            return super().write(file_obj, offset, data)

        def link(self, oldpath, newpath):
            result = super().link(oldpath, newpath)
            if len(sys.argv) > 1 and newpath in (b'/lost-confirmation.bin', b'/resume-lost-confirmation.bin'):
                self.channel.abort()
            return result

    async def raw_terminal(p):
        if p.subsystem or not p.term_type:
            p.exit(1)
            return
        p.stdout.write('ready|')
        while True:
            try:
                text = await p.stdin.read(256)
            except asyncssh.TerminalSizeChanged as e:
                p.stdout.write(f'{e.width}x{e.height}|')
                continue
            if not text:
                return
            if text == 'burst':
                p.stdout.write('x' * (384 * 1024))
            elif text == '\x03':
                (Path(tmp) / 'interrupted').touch()
                p.stdout.write('interrupted|')
            else:
                p.stdout.write(text)

    async def desktop_terminal(p):
        # A fixed screen and cursor-position request test both IPC directions.
        # All flags are in the temporary test directory outside the SFTP root.
        nonlocal generation
        generation += 1
        current = generation
        p.channel.set_line_mode(False)
        p.stdout.write('EaseShell loopback ready\r\n')
        if current == 1:
            p.stdout.write('line ' + ('x' * 72 + '\r\n') * 5000)
            p.stdout.write('\x1b[2J\x1b[H\x1b[32m●\x1b[0m  build-02    /srv/demo\r\n\r\n'
                           '\x1b[36m$\x1b[0m  build status\r\n'
                           '   \x1b[32m✓\x1b[0m  terminal     ready\r\n'
                           '   \x1b[32m✓\x1b[0m  workspace    ready\r\n'
                           '   \x1b[32m✓\x1b[0m  中文回显     正常\r\n\r\n'
                           '\x1b[36m$\x1b[0m  \x1b[6n'
                           'ls -F\r\n'
                           '\x1b[34mconfig/    logs/    releases/    scripts/\x1b[0m    README.md    deploy.yaml\r\n\r\n'
                           '\x1b[36m$\x1b[0m  git status -sb\r\n'
                           '## \x1b[32mmain\x1b[0m...\x1b[35morigin/main\x1b[0m\r\n'
                           ' \x1b[31mM\x1b[0m deploy.yaml\r\n'
                           '\x1b[33m??\x1b[0m metrics.csv\r\n\r\n'
                           '\x1b[32mdemo@build-02\x1b[0m \x1b[34m/srv/demo\x1b[0m \x1b[35m(main)\x1b[0m\r\n'
                           '\x1b[36m$\x1b[0m  ')
        else:
            p.stdout.write(f'fresh session {current}\r\n$ ')
        marker = Path(tmp)
        start = asyncio.get_running_loop().time()
        answer = ''
        while not p.stdin.at_eof():
            if (marker / f'exit-{current}').exists():
                p.exit(0)
                return
            if (marker / f'drop-{current}').exists():
                p.channel.get_connection().abort()
                return
            if (marker / 'alt').exists():
                (marker / 'alt').unlink()
                p.stdout.write('\x1b[?1049h\x1b[Hfull screen fixture\x1b[5;2Halternate-buffer')
            if (marker / 'normal').exists():
                (marker / 'normal').unlink()
                p.stdout.write('\x1b[?1049l')
            try:
                data = await asyncio.wait_for(p.stdin.read(128), timeout=0.1)
                if not data:
                    return
                answer += data
                if current == 1 and answer == '\x1b[8;4R':
                    (marker / 'cursor-ok').touch()
                elif current != 1:
                    kind = {'\x1b[I': 'focus', '\x1b[O': 'blur', '\x1b[8;4R': 'replayed cursor', '\r': 'enter', '\n': 'newline', '\x00': 'nul'}.get(data, 'other')
                    if kind == 'other':
                        kind = 'control-' + str(ord(data[0])) if ord(data[0]) < 32 or ord(data[0]) == 127 else 'text'
                    print('Unexpected terminal input', current, kind, len(data),
                          'after', round(asyncio.get_running_loop().time() - start, 2), flush=True)
                    (marker / 'unexpected-input').touch()
            except asyncssh.TerminalSizeChanged as e:
                (marker / 'resized').write_text(f'{e.width} × {e.height}', encoding='utf8')
            except asyncio.TimeoutError:
                pass

    generation = 0
    async def shell(p):
        if p.command and 'test -r /proc/stat' in p.command:
            p.stdout.write('banner\n@cpu\ncpu 1 2 3 4 5 6 7 8\n@mem\nMemTotal: 100 kB\n@end\n')
            p.exit(0)
            return
        if p.command == 'LC_ALL=C df -Pk':
            p.stdout.write('/dev/test 100 36 59 38% /\n')
            p.exit(0)
            return
        if (Path(tmp) / 'desktop-terminal').exists() and p.get_extra_info('sockname')[1] == second.get_port():
            await desktop_terminal(p)
            return
        if (Path(tmp) / 'report-directory').exists():
            p.stdout.write('\x1b]7;file://127.0.0.1/logs\x07')
        p.stdout.write('EaseShell loopback ready\n$ ')
        while True:
            try:
                line = await p.stdin.readline()
            except asyncssh.TerminalSizeChanged:
                continue
            if not line or line.strip() == 'exit':
                break
            p.stdout.write('received ' + line.strip() + '\n$ ')
        p.exit(0)

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp) / 'remote'
        root.mkdir()
        (root / 'logs').mkdir()
        (root / 'welcome.txt').write_text('EaseShell', encoding='utf8')
        key = Path(tmp) / 'demo.key'
        test_key.write_private_key(key, passphrase=password)
        async with await asyncssh.create_server(Server, '127.0.0.1', 0,
                server_host_keys=[host_key], process_factory=shell,
                sftp_factory=lambda ch: TestFiles(ch, chroot=str(root))) as listener:
            port = str(listener.get_port())
            fingerprint = host_key.get_fingerprint()
            if len(sys.argv) == 1:
                print('127.0.0.1', port, 'demo', fingerprint, password, key, flush=True)
                await asyncio.Event().wait()
            else:
                env = dict(os.environ, EASE_PORT=port, EASE_FP=fingerprint,
                           EASE_PASSWORD=password, EASE_KEY=str(key), EASE_TMP=tmp)
                other = Path(tmp) / 'other'
                other.mkdir()
                other_key = asyncssh.generate_private_key("ssh-ed25519")
                async with await asyncssh.create_server(
                        Server, '127.0.0.1', 0, server_host_keys=[other_key], process_factory=shell,
                        sftp_factory=lambda ch: asyncssh.SFTPServer(ch, chroot=str(other))) as second:
                    env.update(EASE_SECOND_PORT=str(second.get_port()), EASE_SECOND_PIN=other_key.get_fingerprint())
                    async with await asyncssh.create_server(
                            Server, '127.0.0.1', 0, server_host_keys=[host_key],
                            process_factory=raw_terminal, line_editor=False) as raw:
                        env['EASE_RAW_PORT'] = str(raw.get_port())
                        proc = await asyncio.to_thread(subprocess.run, sys.argv[1:], env=env)
                result = proc.returncode
                if result:
                    raise SystemExit(result)
                if batch_requests['lstat']:
                    print('Two scans of 135 files:', batch_requests, flush=True)
                if env.get('EASE_LARGE') == '1':
                    def digest(path):
                        with path.open('rb') as f:
                            return hashlib.file_digest(f, 'sha256').hexdigest()
                    files = [Path(tmp)/'big-source', root/'big.bin', Path(tmp)/'big-copy']
                    if any(p.stat().st_size != 2**30 for p in files) or len(set(map(digest,files))) != 1:
                        raise ValueError('Large transfer verification failed')
                    print('1 GiB source, remote and download match:',digest(files[0]))

if __name__ == '__main__':
    if sys.platform == 'win32':
        asyncio.set_event_loop_policy(asyncio.WindowsSelectorEventLoopPolicy())
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        pass
